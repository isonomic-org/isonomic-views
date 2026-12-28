// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The functions that write values for a reader: numbers, money, dates, times, relative
//! time and plurals, by the reader's locale (see [`LOCALE`]) and in the reader's zone.

use crate::{
    Value, date,
    eval::{EvalError, EvalResult, Evaluator, type_err},
    instant,
    locale::{Fields, LOCALE, Locale, MISSING, Tokens},
    time,
};

/// The functions this module answers.
pub(crate) const NAMES: &[&str] = &[
    "number",
    "currency",
    "percent",
    "compact",
    "formatDate",
    "formatTime",
    "formatDateTime",
    "relativeTime",
    "plural",
];

const DAY: f64 = 86_400.0;

/// The reader's locale, as the scope gives it; English without one.
pub(crate) fn locale(ev: &Evaluator<'_>) -> Locale {
    ev.outer(LOCALE)
        .and_then(|v| v.as_str().map(Locale::of))
        .unwrap_or_default()
}

/// The reader's offset from UTC in seconds and the zone's name, from the clock.
fn zone(ev: &Evaluator<'_>) -> (f64, Option<String>) {
    let clock = ev.outer(time::CLOCK);
    let off = time::read(clock.clone()).map_or(0.0, |c| c.1);
    let name = clock.and_then(|c| c.field("zone").as_str().map(str::to_string));
    (off, name)
}

/// An offset in whole seconds, held to a day either way.
fn whole(off: f64) -> i32 {
    off.clamp(-DAY, DAY) as i32
}

fn text(ev: &Evaluator<'_>, v: Option<&Value>) -> Result<Option<String>, EvalError> {
    v.filter(|v| !v.is_null())
        .map(|v| crate::bounded::text(ev, v))
        .transpose()
}

fn decimals(v: Option<&Value>) -> Option<usize> {
    v.and_then(Value::as_num)
        .map(|n| if n.is_nan() { 0.0 } else { n.clamp(0.0, 10.0) } as usize)
}

/// A number for a format, or none when it is missing (null or NaN), which shows as a dash.
fn amount(name: &str, v: &Value) -> Result<Option<f64>, EvalError> {
    match v {
        Value::Null => Ok(None),
        Value::Num(n) if n.is_nan() => Ok(None),
        Value::Num(n) => Ok(Some(*n)),
        other => Err(type_err(name, other)),
    }
}

pub(crate) fn call(ev: &mut Evaluator<'_>, n: &str, v: &[Value]) -> EvalResult {
    let loc = locale(ev);
    let shown = |s: String| Ok(Value::str(s));
    match n {
        "number" | "currency" | "percent" | "compact" => {
            let Some(x) = amount(n, &v[0])? else {
                return shown(MISSING.into());
            };
            shown(match n {
                "number" => loc.number(x, decimals(v.get(1)).unwrap_or(0)),
                "currency" => {
                    let code = text(ev, v.get(1))?.unwrap_or_else(|| "USD".into());
                    let d = v.get(2).map(|d| decimals(Some(d)).unwrap_or(2));
                    loc.currency(x, &code, d)
                }
                "percent" => loc.percent(x, decimals(v.get(1)).unwrap_or(0)),
                _ if text(ev, v.get(1))?.as_deref().map(str::trim) == Some("long") => {
                    loc.compact_long(x)
                }
                _ => loc.compact(x),
            })
        }
        "plural" => plural(ev, &loc, v),
        "formatDate" => {
            if v[0].is_null() {
                return shown(MISSING.into());
            }
            let day = day_of(n, &v[0])?;
            let pat = text(ev, v.get(1))?;
            shown(loc.date(day, pat.as_deref().unwrap_or("medium")))
        }
        "formatTime" => {
            if v[0].is_null() || v[0].as_num().is_some_and(f64::is_nan) {
                return shown(MISSING.into());
            }
            let pat = text(ev, v.get(1))?.unwrap_or_else(|| "HH:mm".into());
            let pat = loc.time_style(&pat).map_or(pat, str::to_string);
            let (off, _) = zone(ev);
            // Text is a time of day as a picker stores it: shown as written, in no zone.
            let secs = match v[0].as_str().map(time::seconds_of) {
                Some(Some(t)) => t,
                Some(None) => return Err(type_err(n, &v[0])),
                None => {
                    let t = v[0].as_num().ok_or_else(|| type_err(n, &v[0]))?;
                    t + off
                }
            };
            let f = Fields {
                seconds: secs.rem_euclid(DAY).floor() as u32,
                offset: whole(off),
                ..Fields::default()
            };
            shown(loc.render(&pat, Tokens::Time, &f))
        }
        "formatDateTime" => date_time(ev, &loc, v),
        _ => relative(ev, &loc, v),
    }
}

fn day_of(name: &str, v: &Value) -> Result<i64, EvalError> {
    match v {
        Value::Date(d) => Ok(*d),
        Value::Str(s) => date::parse_loose(s).ok_or_else(|| type_err(name, v)),
        _ => Err(type_err(name, v)),
    }
}

/// When a value happens: seconds since 1970 in UTC, and the offset it was written in when
/// that is not the reader's own. A time written without a zone is the reader's local time.
fn moment(name: &str, v: &Value, reader: i32) -> Result<Option<(f64, Option<i32>)>, EvalError> {
    let local = |day: i64, secs: u32| day as f64 * DAY + f64::from(secs);
    Ok(match v {
        Value::Null => None,
        Value::Num(t) if !t.is_finite() => None,
        Value::Num(t) => Some((*t, None)),
        Value::Date(d) => Some((local(*d, 0) - f64::from(reader), None)),
        Value::Str(s) => match instant::parse(s) {
            Some(st) => {
                let off = st.offset.unwrap_or(reader);
                let named = st.offset.filter(|o| *o != reader);
                Some((local(st.day, st.seconds) - f64::from(off), named))
            }
            None => {
                let d = date::parse_loose(s).ok_or_else(|| type_err(name, v))?;
                Some((local(d, 0) - f64::from(reader), None))
            }
        },
        other => return Err(type_err(name, other)),
    })
}

/// `formatDateTime(t, pattern?)`: the moment in the reader's zone. A time written in another
/// zone is moved into the reader's, and the reader's zone is named so it is not mistaken for
/// the one it was written in.
fn date_time(ev: &Evaluator<'_>, loc: &Locale, v: &[Value]) -> EvalResult {
    let (reader, zone_name) = zone(ev);
    let reader = whole(reader);
    let Some((t, other)) = moment("formatDateTime", &v[0], reader)? else {
        return Ok(Value::str(MISSING));
    };
    let pat = text(ev, v.get(1))?.unwrap_or_else(|| "medium".into());
    let pat = match loc.date_time_style(&pat) {
        Some(p) if other.is_some() && !p.contains('z') => format!("{p} z"),
        Some(p) => p,
        None => pat,
    };
    let local = t + f64::from(reader);
    let f = Fields {
        day: (local / DAY).floor() as i64,
        seconds: local.rem_euclid(DAY).floor() as u32,
        offset: reader,
        zone: zone_name.as_deref(),
    };
    Ok(Value::str(loc.render(&pat, Tokens::DateTime, &f)))
}

/// `relativeTime(t)`: how long from now, by the host's clock. A date counts whole days
/// from today. Null without a clock.
fn relative(ev: &Evaluator<'_>, loc: &Locale, v: &[Value]) -> EvalResult {
    let Some((now, off)) = time::read(ev.outer(time::CLOCK)) else {
        return Ok(Value::Null);
    };
    let day = match &v[0] {
        Value::Date(d) => Some(*d),
        Value::Str(s) if instant::parse(s).is_none() => date::parse_loose(s),
        _ => None,
    };
    if let Some(d) = day {
        let days = date::days_between(time::day(now, off), d);
        return Ok(Value::str(crate::locale::relative(loc, days * DAY, true)));
    }
    let reader = whole(off);
    Ok(Value::str(match moment("relativeTime", &v[0], reader)? {
        Some((t, _)) => crate::locale::relative(loc, t - now, false),
        None => MISSING.into(),
    }))
}

/// `plural(n, one, many)` or `plural(n, {one, few, many, other, "=0"})`: the number with the
/// word its plural category takes in the reader's language. In a record, `#` in the chosen
/// text stands for the number; an exact `=n` key wins over the category and is the whole
/// wording, and `other` stands in for a category it lacks.
fn plural(ev: &Evaluator<'_>, loc: &Locale, v: &[Value]) -> EvalResult {
    // A missing count (null or NaN) is a dash with the `other` form; any other value that is
    // not a number counts as 0.
    let k = match &v[0] {
        Value::Null => None,
        Value::Num(n) if n.is_nan() => None,
        other => Some(other.as_num().unwrap_or(0.0)),
    };
    let num = k.map_or_else(|| MISSING.to_string(), |k| loc.number_full(k));
    let cat = k.map_or(crate::Plural::Other, |k| loc.plural(k));
    if v.len() == 3 {
        let word = text(ev, Some(&v[if cat.name() == "one" { 1 } else { 2 }]))?;
        return Ok(Value::str(format!("{num} {}", word.unwrap_or_default())));
    }
    let Value::Map(forms) = &v[1] else {
        return Err(type_err("plural", &v[1]));
    };
    let exact = k.and_then(|k| forms.get(&format!("={}", crate::value::fmt_num(k))));
    if let Some(form) = exact.filter(|f| !f.is_null()) {
        // An exact form is the whole wording: `no seats`.
        let form = crate::bounded::text(ev, form)?;
        return fill(ev, &form, &num).map(Value::str);
    }
    let chosen = [cat.name(), "other"]
        .iter()
        .find_map(|key| forms.get(*key).filter(|f| !f.is_null()));
    let Some(form) = chosen else {
        return Ok(Value::str(num));
    };
    let form = crate::bounded::text(ev, form)?;
    Ok(Value::str(if form.contains('#') {
        fill(ev, &form, &num)?
    } else {
        format!("{num} {form}")
    }))
}

/// `form` with each `#` replaced by `num`, refused before it is built when it would pass the
/// text limit.
fn fill(ev: &Evaluator<'_>, form: &str, num: &str) -> Result<String, EvalError> {
    let marks = form.matches('#').count();
    let len = form.len() - marks + marks.saturating_mul(num.len());
    crate::bounded::keep(ev, len, form.len().max(num.len()))?;
    Ok(form.replace('#', num))
}
