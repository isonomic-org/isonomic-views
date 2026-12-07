// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Conversions between view dates (days since 1970-01-01) and the date picker's values.

use chrono::{NaiveDate, NaiveTime, Timelike};
use ui::component::{calendar::Date, date_picker::DateTime};
use views_expr::Value;

/// How a date picker takes its value. The picker is built again when this changes.
#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) struct Mode {
    /// A first and a last day.
    pub range: bool,
    /// A time of day with the day. Never with `range`.
    pub time: bool,
    /// The time is shown on a 12-hour clock with AM and PM.
    pub twelve: bool,
}

/// The earliest and the latest day a picker takes, as view dates.
pub(crate) type Bounds = (Option<i64>, Option<i64>);

fn epoch() -> NaiveDate {
    NaiveDate::from_ymd_opt(1970, 1, 1).unwrap_or_default()
}

/// A view date as a calendar day; nothing for a day the calendar cannot hold.
pub fn to_naive(days: i64) -> Option<NaiveDate> {
    epoch().checked_add_signed(chrono::Duration::try_days(days)?)
}

pub fn from_naive(d: NaiveDate) -> i64 {
    (d - epoch()).num_days()
}

/// What the picker should hold for a bound value: one day, or with `range` a first and a
/// last day. A value that is neither leaves the picker empty.
pub fn to_picker(v: &Value, range: bool) -> Date {
    if range {
        match views_runtime::span_of(v).map(|(a, b)| (to_naive(a), to_naive(b))) {
            Some((Some(a), Some(b))) => Date::Range(Some(a), Some(b)),
            _ => Date::Range(None, None),
        }
    } else {
        Date::Single(views_runtime::day_of(v).and_then(to_naive))
    }
}

/// The value to store for what the picker holds: a date, the record `{start, end}` of a
/// whole range, or null for nothing. A range with one end only is no value yet.
pub fn from_picker(v: &DateTime) -> Option<Value> {
    let day = |d: chrono::NaiveDateTime| Value::Date(from_naive(d.date()));
    match v {
        DateTime::Single(d) => Some(d.map_or(Value::Null, day)),
        DateTime::Range(None, None) => Some(Value::Null),
        DateTime::Range(Some(a), Some(b)) => Some(Value::map(
            [("start".to_string(), day(*a)), ("end".to_string(), day(*b))]
                .into_iter()
                .collect(),
        )),
        DateTime::Range(..) => None,
    }
}

/// What a picker of a day with a time should hold for a bound value: the day and its time,
/// midnight for a day without one. A value that is no day leaves the picker empty.
pub fn to_picker_at(v: &Value) -> DateTime {
    let at = views_runtime::moment_of(v).and_then(|(day, minutes)| {
        let minutes = minutes.unwrap_or(0);
        let time = NaiveTime::from_hms_opt(minutes / 60 % 24, minutes % 60, 0)?;
        Some(to_naive(day)?.and_time(time))
    });
    DateTime::Single(at)
}

/// The value to store for a day with a time: text like "2027-03-14T09:30", or null for
/// nothing.
pub fn from_picker_at(v: &DateTime) -> Value {
    match v.start() {
        Some(at) => Value::str(views_expr::stamp(
            from_naive(at.date()),
            at.hour() * 60 + at.minute(),
        )),
        None => Value::Null,
    }
}
