// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rules a `Form` checks on its fields without a formula from the author: `required`,
//! `minLength` and `maxLength` on text, `min` and `max` on a number, and the shape of an
//! address in a `TextField` of type `email`, `min` and `max` on a `TimePicker`, a
//! `DatePicker` and a `MonthPicker`, every digit of a `CodeInput`, and an offered color in a
//! `ColorPicker`, and the shape a `pattern` names on text. An empty field that is not
//! required breaks no rule. A field's `messages` record can put a rule in its own words.

use views_expr::{
    Value, fmt_num, format_date, from_civil, is_email, iso_date, parse_clock, parse_date,
    parse_month, parse_stamp, to_civil,
};
use views_ir::NodeId;

use crate::{Frame, PATTERNS, Runtime, pattern_holds, pattern_text, picked_color};

/// What an empty required field says after a stopped submit.
pub const REQUIRED_TEXT: &str = "This field is required.";

/// The first rule a field breaks. More rules may be added, so a `match` needs a `_` arm.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Problem {
    /// Required, and it holds nothing.
    Required,
    /// Fewer characters than `minLength`.
    TooShort(usize),
    /// More characters than `maxLength`.
    TooLong(usize),
    /// A number under `min`.
    Below(f64),
    /// A number over `max`.
    Above(f64),
    /// A `TextField` of type `email` that holds no address.
    NotEmail,
    /// A time or a day before `min`, which is given as it is written.
    Before(String),
    /// A time or a day after `max`.
    After(String),
    /// A `CodeInput` with fewer digits than its `length`.
    Incomplete(usize),
    /// A `CodeInput` with more digits than its `length`.
    ExtraDigits(usize),
    /// A `CodeInput` that holds something other than digits.
    NotDigits,
    /// Text that does not have the shape its `pattern` names.
    Pattern(&'static str),
}

/// How many digits a `CodeInput` takes when it names no `length`.
pub const CODE_LENGTH: usize = 6;

/// The most digits a `CodeInput` takes.
pub const MAX_CODE_LENGTH: usize = 12;

/// The digits a `CodeInput` with this `length` takes: a whole number from 1 to 12, or 6 when
/// it names none. A part of a digit is dropped.
pub fn code_length(v: &Value) -> usize {
    let n = match v {
        Value::Num(n) => Some(*n),
        Value::Str(s) => s.trim().parse().ok(),
        _ => None,
    };
    match n.filter(|n| n.is_finite() && *n >= 1.0) {
        Some(n) => (n as usize).min(MAX_CODE_LENGTH),
        None => CODE_LENGTH,
    }
}

/// The digits of a code that a `CodeInput` shows for a bound value: the leading digits of
/// its text, at most `length` of them. A number is read as its digits.
pub fn code_digits(v: &Value, length: usize) -> String {
    let text = match v {
        Value::Null => return String::new(),
        v => v.to_text(),
    };
    text.trim()
        .chars()
        .take_while(char::is_ascii_digit)
        .take(length)
        .collect()
}

/// The minutes since midnight of a time of day written "HH:MM" on the 24-hour clock, as a
/// `TimePicker` stores it. Seconds after the minutes are read and dropped; anything else,
/// also a time with AM or PM, is no time.
pub fn parse_time(s: &str) -> Option<u32> {
    let s = s.trim();
    let clock = s.bytes().all(|b| b.is_ascii_digit() || b == b':');
    parse_clock(s).filter(|_| clock)
}

/// A time of day as the text a `TimePicker` stores.
pub fn format_time(minutes: u32) -> String {
    format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
}

/// The days from 0001-01-01 to 9999-12-31: the years a date is written with.
const DAYS: std::ops::RangeInclusive<i64> = -719_162..=2_932_896;

/// A value as a day: a date in the years 1 to 9999, or text that reads as one.
pub fn day_of(v: &Value) -> Option<i64> {
    match v {
        Value::Date(d) => Some(*d),
        Value::Str(s) => parse_date(s),
        _ => None,
    }
    .filter(|d| DAYS.contains(d))
}

/// The first and the last day of what a `DatePicker` with `range` stores: a record with
/// `start` and `end`, both days, the last not before the first.
pub fn span_of(v: &Value) -> Option<(i64, i64)> {
    let Value::Map(_) = v else { return None };
    let (a, b) = (day_of(&v.field("start"))?, day_of(&v.field("end"))?);
    (a <= b).then_some((a, b))
}

/// A value as a day and, where it names one, a time of day in minutes: a date, text that
/// reads as a day, or text like "2027-03-14T09:30", which a `DatePicker` with `time` stores.
/// A day followed by `T` or a space and a time that is no time of day, such as
/// "2027-03-14T25:00", is no moment at all.
pub fn moment_of(v: &Value) -> Option<(i64, Option<u32>)> {
    let day = day_of(v)?;
    let Some(s) = v.as_str().map(str::trim) else {
        return Some((day, None));
    };
    if !matches!(s.as_bytes().get(10), Some(b'T' | b' ')) {
        return Some((day, None));
    }
    let (_, minutes) = parse_stamp(s)?;
    Some((day, Some(minutes)))
}

/// A value as a month, counted in months from year 0: text "YYYY-MM" as a `MonthPicker`
/// stores it, or the month a day lies in.
pub fn month_of(v: &Value) -> Option<i64> {
    let (y, m) = match v.as_str().and_then(parse_month) {
        Some(ym) => ym,
        None => {
            let (y, m, _) = to_civil(day_of(v)?);
            (y, m)
        }
    };
    Some(y * 12 + i64::from(m) - 1)
}

/// The year and the month (1 to 12) of a month counted from year 0.
pub fn year_month(months: i64) -> (i64, u32) {
    (months.div_euclid(12), months.rem_euclid(12) as u32 + 1)
}

/// A month counted from year 0 in words: "March 2027".
pub fn month_name(months: i64) -> String {
    let (y, m) = year_month(months);
    format_date(from_civil(y, m, 1), "MMMM yyyy")
}

/// [`month_name`] by the reader's locale: "März 2027", "2027年3月".
pub fn month_name_in(months: i64, loc: &views_expr::Locale) -> String {
    let (y, m) = year_month(months);
    loc.year_month(y, m)
}

impl Problem {
    /// The line shown under the field.
    pub fn text(&self) -> String {
        let chars = |n: &usize| if *n == 1 { "character" } else { "characters" };
        match self {
            Problem::Required => REQUIRED_TEXT.to_string(),
            Problem::TooShort(n) => format!("Use at least {n} {}.", chars(n)),
            Problem::TooLong(n) => format!("Use at most {n} {}.", chars(n)),
            Problem::Below(n) => format!("Enter {} or more.", fmt_num(*n)),
            Problem::Above(n) => format!("Enter {} or less.", fmt_num(*n)),
            Problem::NotEmail => "Enter an email address.".to_string(),
            Problem::Before(t) => format!("Pick {t} or later."),
            Problem::After(t) => format!("Pick {t} or earlier."),
            Problem::Incomplete(1) => "Enter the digit.".to_string(),
            Problem::Incomplete(n) => format!("Enter all {n} digits."),
            Problem::ExtraDigits(1) => "Enter only one digit.".to_string(),
            Problem::ExtraDigits(n) => format!("Enter only {n} digits."),
            Problem::NotDigits => "Use digits only.".to_string(),
            Problem::Pattern(name) => pattern_text(name).to_string(),
        }
    }

    /// The prop that sets the rule, as `messages` names it: `required`, `minLength`,
    /// `maxLength`, `min`, `max`, `type`, `length` or `pattern`.
    pub fn rule(&self) -> &'static str {
        match self {
            Problem::Required => "required",
            Problem::TooShort(_) => "minLength",
            Problem::TooLong(_) => "maxLength",
            Problem::Below(_) | Problem::Before(_) => "min",
            Problem::Above(_) | Problem::After(_) => "max",
            Problem::NotEmail => "type",
            Problem::Incomplete(_) | Problem::ExtraDigits(_) | Problem::NotDigits => "length",
            Problem::Pattern(_) => "pattern",
        }
    }
}

/// Whether the list `held` holds the value of one of `options` (texts, or records with a
/// value, else a label), compared as the boxes compare them: equal, or written alike.
fn ticks_an_option(held: &Value, options: &Value) -> bool {
    let held = held.as_list().unwrap_or(&[]);
    options.as_list().unwrap_or(&[]).iter().any(|o| {
        let v = match o {
            Value::Map(_) if o.field("value").is_null() => o.field("label"),
            Value::Map(_) => o.field("value"),
            other => other.clone(),
        };
        held.iter().any(|h| *h == v || h.to_text() == v.to_text())
    })
}

/// Whether a field of this tag holds nothing with the value `v`.
fn blank(tag: &str, v: &Value) -> bool {
    match (tag, v) {
        (_, Value::Null) => true,
        // A group of boxes holds the list of the ticked values; anything else ticks none.
        ("CheckboxGroup", v) => v.as_list().is_none_or(<[Value]>::is_empty),
        // Text that is no time of day.
        ("TimePicker", v) => v.as_str().and_then(parse_time).is_none(),
        ("MonthPicker", v) => month_of(v).is_none(),
        // Neither a day nor a first and a last day.
        ("DatePicker", v) => moment_of(v).is_none() && span_of(v).is_none(),
        (_, Value::Str(s)) => s.trim().is_empty(),
        (_, Value::List(l)) => l.is_empty(),
        // A box that must be ticked, a switch that must be on.
        ("Checkbox" | "Switch", v) => !v.truthy(),
        // No star lit.
        ("Rating", Value::Num(n)) => n.is_nan() || *n <= 0.0,
        _ => false,
    }
}

impl Runtime {
    pub(crate) fn flag(&self, id: NodeId, prop: &str, frame: &Frame) -> bool {
        if prop == "disabled" {
            return self.disabled(id, frame);
        }
        match self.eval(id, prop, frame) {
            Value::Str(s) => &*s == "true",
            v => v.truthy(),
        }
    }

    /// A number prop; nothing when it is missing or not a finite number.
    fn limit(&self, id: NodeId, prop: &str, frame: &Frame) -> Option<f64> {
        let n = match self.eval(id, prop, frame) {
            Value::Num(n) => n,
            Value::Str(s) => s.trim().parse().ok()?,
            _ => return None,
        };
        n.is_finite().then_some(n)
    }

    /// A length prop, in whole characters.
    fn length(&self, id: NodeId, prop: &str, frame: &Frame) -> Option<usize> {
        let n = self.limit(id, prop, frame)?;
        (n >= 0.0).then_some(n as usize)
    }

    /// Whether the field `id` is required and holds nothing.
    pub fn field_missing(&self, id: NodeId, frame: &Frame) -> bool {
        self.field_problem(id, frame) == Some(Problem::Required)
    }

    /// The line the field `id` shows for the first rule it breaks now: the author's own words
    /// for that rule in its `messages` record (`messages={{required: "Tell us your name."}}`),
    /// or else the standard line. Words that are blank give the standard line.
    pub fn field_line(&self, id: NodeId, frame: &Frame) -> Option<String> {
        let problem = self.field_problem(id, frame)?;
        let own = self.eval(id, "messages", frame).field(problem.rule());
        // The standard line of a required field is one of the engine's words.
        let standard = || match problem {
            Problem::Required => self.words().get("field.required").to_string(),
            _ => problem.text(),
        };
        Some(match own {
            Value::Null => standard(),
            v => {
                let t = v.to_text();
                let t = t.trim();
                if t.is_empty() {
                    standard()
                } else {
                    t.to_string()
                }
            }
        })
    }

    /// The first rule the field `id` breaks now, if any. The field's own `error` formula is
    /// not looked at here.
    pub fn field_problem(&self, id: NodeId, frame: &Frame) -> Option<Problem> {
        let tag = self.doc.node(id)?.tag.as_str();
        // A `Field` holds no value: only its own `error` says it is wrong.
        if tag == "Field" {
            return None;
        }
        let value = self.eval(id, "bind", frame);
        let empty = match tag {
            // A box drawn partly checked is not ticked.
            "Checkbox" if self.flag(id, "indeterminate", frame) => true,
            // A raw color, or a name it does not offer, is no color.
            "ColorPicker" => picked_color(&value, &self.eval(id, "colors", frame)).is_none(),
            // Only a ticked option counts: a bound value that is no option ticks no box.
            "CheckboxGroup" => !ticks_an_option(&value, &self.eval(id, "options", frame)),
            _ => blank(tag, &value),
        };
        if empty {
            return self
                .flag(id, "required", frame)
                .then_some(Problem::Required);
        }
        match (tag, &value) {
            ("TextField" | "TextArea", Value::Str(s)) => {
                let len = s.chars().count();
                if let Some(min) = self.length(id, "minLength", frame).filter(|m| len < *m) {
                    return Some(Problem::TooShort(min));
                }
                if let Some(max) = self.length(id, "maxLength", frame).filter(|m| len > *m) {
                    return Some(Problem::TooLong(max));
                }
                let pattern = self.eval(id, "pattern", frame);
                let named = PATTERNS.iter().find(|n| pattern.as_str() == Some(**n));
                if let Some(name) = named.filter(|n| !pattern_holds(n, s.trim())) {
                    return Some(Problem::Pattern(name));
                }
                let email =
                    tag == "TextField" && self.eval(id, "type", frame).as_str() == Some("email");
                (email && !is_email(s.trim())).then_some(Problem::NotEmail)
            }
            ("CodeInput", v) => {
                let length = code_length(&self.eval(id, "length", frame));
                let text = v.to_text();
                let text = text.trim();
                if !text.chars().all(|c| c.is_ascii_digit()) {
                    return Some(Problem::NotDigits);
                }
                match text.len().cmp(&length) {
                    std::cmp::Ordering::Less => Some(Problem::Incomplete(length)),
                    std::cmp::Ordering::Greater => Some(Problem::ExtraDigits(length)),
                    std::cmp::Ordering::Equal => None,
                }
            }
            ("NumberInput", Value::Num(n)) => {
                if let Some(min) = self.limit(id, "min", frame).filter(|m| n < m) {
                    return Some(Problem::Below(min));
                }
                self.limit(id, "max", frame)
                    .filter(|m| n > m)
                    .map(Problem::Above)
            }
            ("TimePicker", Value::Str(t)) => {
                let at = parse_time(t)?;
                // A limit is read as an author writes it: "09:00", "9am", "5:30 PM".
                let limit = |prop| {
                    let v = self.eval(id, prop, frame);
                    v.as_str().and_then(parse_clock)
                };
                if let Some(min) = limit("min").filter(|m| at < *m) {
                    return Some(Problem::Before(format_time(min)));
                }
                limit("max")
                    .filter(|m| at > *m)
                    .map(|max| Problem::After(format_time(max)))
            }
            ("MonthPicker", v) => {
                let at = month_of(v)?;
                let limit = |prop| month_of(&self.eval(id, prop, frame));
                if let Some(min) = limit("min").filter(|m| at < *m) {
                    return Some(Problem::Before(month_name(min)));
                }
                limit("max")
                    .filter(|m| at > *m)
                    .map(|max| Problem::After(month_name(max)))
            }
            ("DatePicker", v) => {
                let limit = |prop| moment_of(&self.eval(id, prop, frame));
                // A limit as it is written: a day, and its time of day when it has one.
                let written = |(day, at): (i64, Option<u32>)| match at {
                    Some(at) => format!("{} {}", iso_date(day), format_time(at)),
                    None => iso_date(day),
                };
                if let Some((day, Some(at))) = moment_of(v).filter(|_| span_of(v).is_none()) {
                    // A day with a time: a limit without one stands for that whole day.
                    let early = |l: &(i64, Option<u32>)| (day, at) < (l.0, l.1.unwrap_or(0));
                    let late = |l: &(i64, Option<u32>)| (day, at) > (l.0, l.1.unwrap_or(1439));
                    if let Some(min) = limit("min").filter(early) {
                        return Some(Problem::Before(written(min)));
                    }
                    return limit("max")
                        .filter(late)
                        .map(|m| Problem::After(written(m)));
                }
                let (first, last) = span_of(v).or_else(|| moment_of(v).map(|(d, _)| (d, d)))?;
                if let Some(min) = limit("min").filter(|m| first < m.0) {
                    return Some(Problem::Before(iso_date(min.0)));
                }
                limit("max")
                    .filter(|m| last > m.0)
                    .map(|max| Problem::After(iso_date(max.0)))
            }
            _ => None,
        }
    }
}
