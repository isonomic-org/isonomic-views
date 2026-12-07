// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rules a `Form` checks on its fields without a formula from the author: `required`,
//! `minLength` and `maxLength` on text, `min` and `max` on a number, and the shape of an
//! address in a `TextField` of type `email`, and `min` and `max` on a `TimePicker` and a
//! `DatePicker`. An empty field that is not required breaks no rule.

use views_expr::{Value, fmt_num, is_email, iso_date, parse_date};
use views_ir::NodeId;

use crate::{Frame, Runtime};

/// What an empty required field says after a stopped submit.
pub const REQUIRED_TEXT: &str = "This field is required.";

/// The first rule a field breaks.
#[derive(Clone, Debug, PartialEq)]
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
}

/// The minutes since midnight of a time of day written "HH:MM" on the 24-hour clock.
/// Seconds after the minutes are read and dropped; anything else is no time.
pub fn parse_time(s: &str) -> Option<u32> {
    let mut parts = s.trim().split(':');
    let mut part = |most: u32| {
        let p = parts.next()?;
        let ok = (1..=2).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit());
        p.parse::<u32>().ok().filter(|n| ok && *n <= most)
    };
    let (h, m) = (part(23)?, part(59)?);
    match parts.next() {
        None => Some(h * 60 + m),
        Some(_) if parts.next().is_some() => None,
        Some(sec) => {
            let ok = sec.len() == 2 && sec.bytes().all(|b| b.is_ascii_digit());
            let sec = sec.parse::<u32>().ok().filter(|n| ok && *n <= 59);
            sec.map(|_| h * 60 + m)
        }
    }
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
        }
    }
}

/// Whether a field of this tag holds nothing with the value `v`.
fn blank(tag: &str, v: &Value) -> bool {
    match (tag, v) {
        (_, Value::Null) => true,
        // Text that is no time of day.
        ("TimePicker", v) => v.as_str().and_then(parse_time).is_none(),
        // Neither a day nor a first and a last day.
        ("DatePicker", v) => day_of(v).is_none() && span_of(v).is_none(),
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

    /// The first rule the field `id` breaks now, if any. The field's own `error` formula is
    /// not looked at here.
    pub fn field_problem(&self, id: NodeId, frame: &Frame) -> Option<Problem> {
        let tag = self.doc.node(id)?.tag.as_str();
        let value = self.eval(id, "bind", frame);
        if blank(tag, &value) {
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
                let email =
                    tag == "TextField" && self.eval(id, "type", frame).as_str() == Some("email");
                (email && !is_email(s.trim())).then_some(Problem::NotEmail)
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
                let limit = |prop| {
                    let v = self.eval(id, prop, frame);
                    v.as_str().and_then(parse_time)
                };
                if let Some(min) = limit("min").filter(|m| at < *m) {
                    return Some(Problem::Before(format_time(min)));
                }
                limit("max")
                    .filter(|m| at > *m)
                    .map(|max| Problem::After(format_time(max)))
            }
            ("DatePicker", v) => {
                let (first, last) = span_of(v).or_else(|| day_of(v).map(|d| (d, d)))?;
                let limit = |prop| day_of(&self.eval(id, prop, frame));
                if let Some(min) = limit("min").filter(|m| first < *m) {
                    return Some(Problem::Before(iso_date(min)));
                }
                limit("max")
                    .filter(|m| last > *m)
                    .map(|max| Problem::After(iso_date(max)))
            }
            _ => None,
        }
    }
}
