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
    let offset = c
        .field("offset")
        .as_num()
        .filter(|o| o.is_finite())
        .unwrap_or(0.0)
        * 60.0;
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

/// Two digits at most, all digits, no more than `most`.
fn digits(p: &str, most: u32) -> Option<u32> {
    let ok = (1..=2).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit());
    p.parse::<u32>().ok().filter(|n| ok && *n <= most)
}

/// The minutes since midnight of a time of day written on the 24-hour clock: "09:30" or
/// "9:30". Seconds after the minutes ("09:30:15") are read and dropped.
fn parse_24(s: &str) -> Option<u32> {
    let mut parts = s.split(':');
    let (h, m) = (digits(parts.next()?, 23)?, digits(parts.next()?, 59)?);
    match (parts.next(), parts.next()) {
        (None, _) => Some(h * 60 + m),
        (Some(sec), None) if sec.len() == 2 => digits(sec, 59).map(|_| h * 60 + m),
        _ => None,
    }
}

/// The minutes since midnight of a time of day as an author writes it: on the 24-hour clock
/// ("09:30", "17:05"), or on the 12-hour clock with AM or PM ("9am", "9:30 PM", "12 am").
pub fn parse_clock(s: &str) -> Option<u32> {
    let s = s.trim();
    if let Some(t) = parse_24(s) {
        return Some(t);
    }
    let low = s.to_ascii_lowercase();
    let (rest, pm) = match (low.strip_suffix("am"), low.strip_suffix("pm")) {
        (Some(r), _) => (r, false),
        (_, Some(r)) => (r, true),
        _ => return None,
    };
    let mut parts = rest.trim_end().split(':');
    let h = digits(parts.next()?, 12).filter(|h| *h >= 1)?;
    let m = match parts.next() {
        Some(m) => digits(m, 59).filter(|_| m.len() == 2)?,
        None => 0,
    };
    if parts.next().is_some() {
        return None;
    }
    Some((h % 12 + if pm { 12 } else { 0 }) * 60 + m)
}

/// The day and the minutes since midnight of a day with a time of day, written
/// "2027-03-14T09:30" (a space may stand for the T; seconds are read and dropped).
pub fn parse_stamp(s: &str) -> Option<(i64, u32)> {
    let s = s.trim();
    let (day, time) = (s.get(..10)?, s.get(11..)?);
    if !matches!(s.as_bytes()[10], b'T' | b' ') {
        return None;
    }
    Some((crate::date::parse_iso(day)?, parse_24(time)?))
}

/// A day with a time of day as text: "2027-03-14T09:30".
pub fn stamp(day: i64, minutes: u32) -> String {
    let (h, m) = (minutes / 60 % 24, minutes % 60);
    format!("{}T{h:02}:{m:02}", crate::date::iso(day))
}

/// The seconds since midnight that text names: a time of day, or the time of a day with one.
pub(crate) fn seconds_of(s: &str) -> Option<f64> {
    let minutes = parse_stamp(s).map(|(_, m)| m).or_else(|| parse_clock(s))?;
    Some(f64::from(minutes) * 60.0)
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

    #[test]
    fn times_of_day_are_read_as_they_are_written() {
        for (s, want) in [
            ("09:30", Some(570)),
            ("9:30", Some(570)),
            (" 17:05:59 ", Some(1025)),
            ("00:00", Some(0)),
            ("23:59", Some(1439)),
            ("9am", Some(540)),
            ("9 AM", Some(540)),
            ("9:30pm", Some(1290)),
            ("12am", Some(0)),
            ("12:15 am", Some(15)),
            ("12pm", Some(720)),
            ("24:00", None),
            ("09:60", None),
            ("9", None),
            ("0am", None),
            ("13pm", None),
            ("9:5pm", None),
            ("9:30:00pm", None),
            ("nine", None),
            ("am", None),
            ("", None),
            ("09:30:1", None),
            ("09:30:00:00", None),
            ("+9:30", None),
            ("٩:٣٠", None),
        ] {
            assert_eq!(parse_clock(s), want, "{s:?}");
        }
    }

    #[test]
    fn a_day_with_a_time_is_read_and_written() {
        let day = crate::date::parse_iso("2027-03-14").unwrap_or_default();
        assert_eq!(parse_stamp("2027-03-14T09:30"), Some((day, 570)));
        assert_eq!(parse_stamp("2027-03-14 09:30:59"), Some((day, 570)));
        assert_eq!(stamp(day, 570), "2027-03-14T09:30");
        for s in [
            "2027-03-14",
            "2027-03-14T",
            "2027-03-14x09:30",
            "2027-02-30T09:30",
            "2027-03-14T24:00",
            "2027-03-14T9am",
            "é027-03-14T09:30",
            "",
        ] {
            assert_eq!(parse_stamp(s), None, "{s:?}");
        }
        assert_eq!(seconds_of("2027-03-14T09:30"), Some(34_200.0));
        assert_eq!(seconds_of("1pm"), Some(46_800.0));
        assert_eq!(seconds_of("soon"), None);
    }
}
