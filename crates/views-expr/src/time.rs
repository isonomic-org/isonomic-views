// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The time of day. A formula never reads a clock itself: `today()` and `now()` ask the scope
//! for [`CLOCK`], which the runtime fills once per frame from the host, so a formula stays a
//! pure function of what it is given.

use std::collections::BTreeMap;

use crate::Value;

/// The scope name `today()` and `now()` read. A view cannot write this name.
pub const CLOCK: &str = "$clock";

const DAY: f64 = 86_400.0;

/// The value a scope gives for [`CLOCK`]: seconds since 1970 in UTC, and the reader's offset
/// from UTC in minutes.
pub fn clock_value(seconds: f64, offset_minutes: i32) -> Value {
    let mut m = BTreeMap::new();
    m.insert("now".to_string(), Value::Num(seconds));
    m.insert("offset".to_string(), Value::Num(f64::from(offset_minutes)));
    Value::map(m)
}

/// `(seconds, offset in seconds)` of a clock value; nothing when there is no clock.
pub(crate) fn read(clock: Option<Value>) -> Option<(f64, f64)> {
    let c = clock?;
    let now = c.field("now").as_num().filter(|n| n.is_finite())?;
    let offset = c.field("offset").as_num().unwrap_or(0.0) * 60.0;
    Some((now, offset))
}

/// The reader's calendar day at `seconds`, as days since 1970-01-01.
pub(crate) fn day(seconds: f64, offset: f64) -> i64 {
    ((seconds + offset) / DAY).floor() as i64
}

/// Format the time of day at `seconds` (shifted by `offset` seconds) with the tokens HH, H,
/// hh, h, mm, ss and a (AM or PM). Other text is literal.
pub(crate) fn format(seconds: f64, offset: f64, pattern: &str) -> String {
    let s = (seconds + offset).rem_euclid(DAY).floor() as u32;
    let (h, m, sec) = (s / 3600, s / 60 % 60, s % 60);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    let mut out = String::new();
    let mut rest = pattern;
    while !rest.is_empty() {
        let (tok, text): (usize, String) = if rest.starts_with("HH") {
            (2, format!("{h:02}"))
        } else if rest.starts_with('H') {
            (1, h.to_string())
        } else if rest.starts_with("hh") {
            (2, format!("{h12:02}"))
        } else if rest.starts_with('h') {
            (1, h12.to_string())
        } else if rest.starts_with("mm") {
            (2, format!("{m:02}"))
        } else if rest.starts_with("ss") {
            (2, format!("{sec:02}"))
        } else if rest.starts_with('a') {
            (1, if h < 12 { "AM" } else { "PM" }.into())
        } else {
            let ch = rest.chars().next().unwrap_or(' ');
            (ch.len_utf8(), ch.to_string())
        };
        out.push_str(&text);
        rest = &rest[tok..];
    }
    out
}

/// A length of time as `m:ss`, or `h:mm:ss` from one hour. A negative length shows as zero.
pub(crate) fn duration(seconds: f64) -> String {
    let s = if seconds.is_finite() {
        seconds.max(0.0).floor().min(359_999_999.0) as u64
    } else {
        0
    };
    let (h, m, sec) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m}:{sec:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_follows_the_readers_offset() {
        // 2026-11-14 23:30 UTC.
        let t = 1_794_699_000.0;
        assert_eq!(crate::date::iso(day(t, 0.0)), "2026-11-14");
        assert_eq!(crate::date::iso(day(t, 3600.0)), "2026-11-15");
        assert_eq!(crate::date::iso(day(-1.0, 0.0)), "1969-12-31");
    }

    #[test]
    fn times_and_lengths_are_formatted() {
        let t = 1_794_699_000.0;
        assert_eq!(format(t, 0.0, "HH:mm"), "23:30");
        assert_eq!(format(t, -5.0 * 3600.0, "h:mm:ss a"), "6:30:00 PM");
        assert_eq!(format(t, 3600.0, "hh.mm a"), "12.30 AM");
        assert_eq!(duration(65.9), "1:05");
        assert_eq!(duration(3725.0), "1:02:05");
        assert_eq!(duration(-4.0), "0:00");
        assert_eq!(duration(f64::NAN), "0:00");
    }
}
