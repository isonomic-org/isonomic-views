// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The text and numbers behind `Stat`, `Progress`, `ProgressRing` and a chart's values: a
//! value through a named format, a stat's value and its change, and a progress value at its
//! edges. The renderer only draws what these give.

use views_expr::{Locale, Value, parse_date, parse_month};

/// The formats a chart's values and a stat's change can take, named like the view's own
/// formatting functions.
pub const FORMATS: &[&str] = &["number", "currency", "percent", "compact", "date"];

/// The fewest decimals, up to `max`, that show `n` as it is.
fn decimals(n: f64, max: usize) -> usize {
    (0..max)
        .find(|d| {
            let k = 10f64.powi(*d as i32);
            ((n * k).round() - n * k).abs() < 1e-9 * k.max(n.abs())
        })
        .unwrap_or(max)
}

fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Num(n) if n.is_finite() => Some(*n),
        Value::Str(s) => s.trim().parse().ok().filter(|n: &f64| n.is_finite()),
        _ => None,
    }
}

/// `v` through the format `format` names: `number` (grouped, up to two decimals),
/// `currency` (dollars), `percent` (a fraction: 0.25 is 25%), `compact` (1.2K) or `date` (a
/// day as "Mar 4", a month as "Mar 2026"). A value the format cannot read is shown as text;
/// an unknown name is an error.
pub fn format_value(v: &Value, format: &str) -> Result<String, String> {
    format_value_in(v, format, &Locale::english())
}

/// [`format_value`] by the reader's locale: its marks, month names and day order.
pub fn format_value_in(v: &Value, format: &str, loc: &Locale) -> Result<String, String> {
    if !FORMATS.contains(&format) {
        return Err(format!("unknown format '{format}'"));
    }
    let day = |z: i64| loc.month_day(z);
    if format == "date" {
        return Ok(match v {
            Value::Date(z) => day(*z),
            Value::Str(s) => match (parse_date(s.get(..10).unwrap_or(s)), parse_month(s)) {
                (Some(z), _) => day(z),
                (None, Some((y, m))) => loc.date(views_expr::from_civil(y, m, 1), "MMM yyyy"),
                _ => v.to_text(),
            },
            other => other.to_text(),
        });
    }
    let Some(n) = number(v) else {
        return Ok(v.to_text());
    };
    Ok(match format {
        "currency" => loc.currency(n, "USD", None),
        "percent" => loc.percent(n, decimals(n * 100.0, 1)),
        "compact" => loc.compact(n),
        _ => loc.number(n, decimals(n, 2)),
    })
}

/// `v` through `format` when one is given and known, else as plain text.
pub fn format_or_text(v: &Value, format: Option<&str>) -> String {
    format_or_text_in(v, format, &Locale::english())
}

/// [`format_or_text`] by the reader's locale.
pub fn format_or_text_in(v: &Value, format: Option<&str>, loc: &Locale) -> String {
    format
        .and_then(|f| format_value_in(v, f, loc).ok())
        .unwrap_or_else(|| v.to_text())
}

/// What a `Stat` shows for its value: a dash for null or empty text, else the value's text,
/// a number with group marks.
pub fn stat_text(value: &Value) -> String {
    stat_text_in(value, &Locale::english())
}

/// [`stat_text`] by the reader's locale.
pub fn stat_text_in(value: &Value, loc: &Locale) -> String {
    match value {
        Value::Null => "\u{2013}".into(),
        Value::Str(s) if s.trim().is_empty() => "\u{2013}".into(),
        Value::Num(n) => loc.number_full(*n),
        other => other.to_text(),
    }
}

/// The text beside a `Progress` label: the value as a whole percent, or a dash while it is
/// unknown (null).
pub fn progress_text(value: Option<f64>) -> String {
    match value {
        Some(v) if v.is_finite() => format!("{}%", v.round()),
        _ => "\u{2013}".into(),
    }
}

/// The palette name a chart series is drawn in, if any: the series' own color first, then
/// the entry of `colors` at its place; a chart of one series falls back on its `color`. None
/// means the next of the theme's series colors.
pub fn series_color<'a>(
    own: Option<&'a str>,
    listed: Option<&'a str>,
    color: Option<&'a str>,
    several: bool,
) -> Option<&'a str> {
    own.or(listed).or(if several { None } else { color })
}

/// Which way a stat's change points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trend {
    Up,
    Down,
    Flat,
}

/// A `Stat`'s change, ready to draw.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Delta {
    pub text: String,
    pub trend: Trend,
    /// The tone it shows in; `None` is the muted text color.
    pub tone: Option<String>,
}

/// A `Stat`'s change from its `delta`: a number gets a sign, goes through `format` and
/// points up (success) or down (danger), or is flat at zero; a text points down when it
/// starts with a minus and up when it starts with a plus. A given `tone` wins. `None` when
/// there is no change to show.
pub fn stat_delta(delta: &Value, format: Option<&str>, tone: Option<&str>) -> Option<Delta> {
    stat_delta_in(delta, format, tone, &Locale::english())
}

/// [`stat_delta`] by the reader's locale.
pub fn stat_delta_in(
    delta: &Value,
    format: Option<&str>,
    tone: Option<&str>,
    loc: &Locale,
) -> Option<Delta> {
    let (text, trend) = match delta {
        Value::Null => return None,
        Value::Num(n) if !n.is_finite() => return None,
        Value::Num(n) => {
            let text = match format {
                Some(_) => format_or_text_in(delta, format, loc),
                None => loc.number_full(*n),
            };
            match n.partial_cmp(&0.0) {
                Some(std::cmp::Ordering::Greater) => (format!("+{text}"), Trend::Up),
                Some(std::cmp::Ordering::Less) => (text, Trend::Down),
                _ => (text, Trend::Flat),
            }
        }
        other => {
            let text = other.to_text().trim().to_string();
            if text.is_empty() {
                return None;
            }
            let trend = match text.chars().next() {
                Some('-' | '\u{2212}') => Trend::Down,
                Some('+') => Trend::Up,
                _ => Trend::Flat,
            };
            (text, trend)
        }
    };
    let tone = match (tone, trend) {
        (Some(t), _) => Some(t.to_string()),
        (None, Trend::Up) => Some("success".into()),
        (None, Trend::Down) => Some("danger".into()),
        // A text without a sign keeps the look it always had.
        (None, Trend::Flat) if !matches!(delta, Value::Num(_)) => Some("success".into()),
        (None, Trend::Flat) => None,
    };
    Some(Delta { text, trend, tone })
}

/// A `Progress` value: from 0 to 100, or `None` for one that is unknown: null, not a
/// number (`0 / 0`), or a value that is no number at all. Below 0 is 0 and above 100 is
/// 100, infinities too.
pub fn progress_value(value: &Value) -> Option<f64> {
    let n = match value {
        Value::Num(n) if !n.is_nan() => Some(*n),
        Value::Str(s) => s.trim().parse().ok().filter(|n: &f64| !n.is_nan()),
        _ => None,
    };
    n.map(|n| n.clamp(0.0, 100.0))
}

/// A `ProgressRing` fill from 0 to 100; null is an empty ring.
pub fn ring_value(value: &Value) -> f64 {
    progress_value(value).unwrap_or(0.0)
}
