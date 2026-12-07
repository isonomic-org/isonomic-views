// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Conversions between view dates (days since 1970-01-01) and the date picker's values.

use chrono::NaiveDate;
use ui::component::{calendar::Date, date_picker::DateTime};
use views_expr::Value;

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
