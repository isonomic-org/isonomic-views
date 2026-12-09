// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Dates and times at their edges: days that do not exist, month steps, the first and last
//! years, negative lengths, the 12-hour clock, unknown pattern letters, and the clock at the
//! reader's midnight and at the widest offsets.

use std::{collections::BTreeMap, panic};

use views_expr::{
    CLOCK, Empty, Evaluator, Limits, Value, clock_value, eval_str, evaluate, fmt_num, parse,
    parse_date,
};

/// 2026-11-14 23:30:00 UTC, a Saturday.
const T: f64 = 1_794_699_000.0;

fn at(src: &str) -> Result<Value, String> {
    eval_str(src, &Empty, Limits::default())
}

fn ev(src: &str) -> Value {
    at(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(src: &str) -> String {
    ev(src).to_text()
}

/// The result with a clock at `seconds` and `offset` minutes east of UTC.
fn clocked(src: &str, seconds: f64, offset: i32) -> String {
    let mut s = BTreeMap::new();
    s.insert(CLOCK.to_string(), clock_value(seconds, offset));
    let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    match evaluate(&e, &s, Limits::default()) {
        Ok(Value::Null) => "null".to_string(),
        Ok(Value::Num(n)) => fmt_num(n),
        Ok(v) => v.to_text(),
        Err(e) => format!("!{:?}", e.kind),
    }
}

fn steps(src: &str) -> u64 {
    let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    let mut ev = Evaluator::new(&Empty, Limits::default());
    let _ = ev.eval(&e);
    ev.steps()
}

fn no_panic(src: &str) -> bool {
    let src = src.to_string();
    let hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let r = panic::catch_unwind(move || at(&src)).is_ok();
    panic::set_hook(hook);
    r
}

#[test]
fn a_day_that_does_not_exist_is_null() {
    for src in [
        "date('2026-02-30')",
        "date('2026-02-29')",
        "date('2026-04-31')",
        "date('2026-13-01')",
        "date('2026-00-10')",
        "date('2026-01-00')",
        "date(2026, 2, 30)",
        "date(2026, 13, 1)",
    ] {
        assert!(ev(src).is_null(), "{src}");
    }
    assert_eq!(text("date('2024-02-29')"), "2024-02-29");
}

#[test]
fn month_steps_clamp_to_the_end_of_the_month() {
    assert_eq!(text("addMonths(date(2026, 1, 31), 1)"), "2026-02-28");
    assert_eq!(text("addMonths(date(2024, 1, 31), 1)"), "2024-02-29");
    assert_eq!(text("addMonths(date(2025, 1, 29), 1)"), "2025-02-28");
    assert_eq!(text("addMonths(date(2024, 3, 31), -1)"), "2024-02-29");
    assert_eq!(text("addMonths(date(2026, 8, 31), 1)"), "2026-09-30");
    assert_eq!(text("addMonths(date(2026, 12, 31), 2)"), "2027-02-28");
    // A clamped day is not given back: two steps are not one double step.
    assert_eq!(
        text("addMonths(addMonths(date(2026, 1, 31), 1), 1)"),
        "2026-03-28"
    );
    assert_eq!(text("addMonths(date(2026, 1, 31), 2)"), "2026-03-31");
}

#[test]
fn month_steps_land_in_the_right_month_on_a_day_no_later() {
    for start in ["2024-01-31", "2026-03-30", "2025-12-29"] {
        let (y0, m0, d0) = (
            ev(&format!("year('{start}')")).as_num().unwrap_or(0.0),
            ev(&format!("month('{start}')")).as_num().unwrap_or(0.0),
            ev(&format!("day('{start}')")).as_num().unwrap_or(0.0),
        );
        for n in -24..=24 {
            let src = format!("addMonths(date('{start}'), {n})");
            let total = y0 * 12.0 + m0 - 1.0 + f64::from(n);
            assert_eq!(
                ev(&format!("year({src})")),
                Value::Num((total / 12.0).floor()),
                "{src}"
            );
            assert_eq!(
                ev(&format!("month({src})")),
                Value::Num(total.rem_euclid(12.0) + 1.0),
                "{src}"
            );
            assert!(
                ev(&format!("day({src})")).as_num().unwrap_or(99.0) <= d0,
                "{src}"
            );
        }
    }
    let one = steps("addMonths(date(2026, 1, 31), 1)");
    let many = steps("addMonths(date(2026, 1, 31), 1000000000000000)");
    assert_eq!(one, many);
}

#[test]
fn years_one_to_9999_and_nothing_outside() {
    assert_eq!(text("date(1, 1, 1)"), "0001-01-01");
    assert_eq!(text("date('0001-01-01')"), "0001-01-01");
    assert_eq!(text("date(9999, 12, 31)"), "9999-12-31");
    assert_eq!(text("weekday(date(1, 1, 1))"), "0");
    for src in [
        "date('0000-12-31')",
        "date('10000-01-01')",
        "date(0, 12, 31)",
        "date(10000, 1, 1)",
        "addDays(date(9999, 12, 31), 1)",
        "addDays(date(1, 1, 1), -1)",
        "date(9999, 12, 31) + 1",
        "date(1, 1, 1) - 1",
        "addMonths(date(9999, 12, 1), 1)",
        "addMonths(date(1, 1, 31), -1)",
    ] {
        assert!(ev(src).is_null(), "{src}");
    }
    assert_eq!(text("date(9999, 12, 31) - date(1, 1, 1)"), "3652058");
    // Every 37th day of the range goes to text and back unchanged.
    let first = parse_date("0001-01-01").unwrap_or_default();
    let last = parse_date("9999-12-31").unwrap_or_default();
    let epoch = parse_date("1970-01-01").unwrap_or_default();
    for z in (first..=last).step_by(37) {
        let iso = text(&format!("text(addDays(date(1970, 1, 1), {}))", z - epoch));
        assert_eq!(parse_date(&iso), Some(z), "{iso}");
    }
}

#[test]
fn huge_counts_give_null_and_never_panic() {
    for src in [
        "addDays(date(2026, 1, 1), pow(10, 400))",
        "addMonths(date(2026, 1, 31), pow(10, 400))",
        "date(2026, 1, 1) + pow(10, 400)",
        "date(2026, 1, 1) - pow(10, 400)",
        "date(pow(10, 400), 1, 1)",
        "date(9000000000000000000, 12, 1)",
        "addDays(date(2026, 1, 1), sqrt(-1))",
    ] {
        assert!(no_panic(src), "{src} panicked");
        assert!(at(src).is_ok_and(|v| v.is_null()), "{src}");
    }
}

#[test]
fn a_negative_length_of_time_shows_as_zero() {
    assert_eq!(text("duration(-90)"), "0:00");
    assert_eq!(text("duration(-0.5)"), "0:00");
    assert_eq!(text("duration(-pow(10, 400))"), "0:00");
    assert_eq!(text("duration(59.9)"), "0:59");
    assert_eq!(text("duration(86400)"), "24:00:00");
    assert_eq!(text("duration(1000000000000)"), "99999:59:59");
    // A number of days is signed: the earlier day first gives a positive count.
    assert_eq!(text("daysBetween('2026-01-10', '2026-01-01')"), "-9");
}

#[test]
fn midnight_is_12_am_and_noon_12_pm() {
    for (secs, want) in [
        (0, "12:00 AM"),
        (59, "12:00 AM"),
        (3600, "1:00 AM"),
        (43_199, "11:59 AM"),
        (43_200, "12:00 PM"),
        (46_800, "1:00 PM"),
        (86_399, "11:59 PM"),
        (86_400, "12:00 AM"),
        (-60, "11:59 PM"),
    ] {
        assert_eq!(
            text(&format!("formatTime({secs}, 'h:mm a')")),
            want,
            "{secs}"
        );
    }
    assert_eq!(text("formatTime('00:00', 'hh a')"), "12 AM");
    assert_eq!(text("formatTime('12:00', 'hh a')"), "12 PM");
}

#[test]
fn an_unknown_pattern_letter_is_written_as_it_is() {
    assert_eq!(text("formatDate(date(2026, 5, 5), 'QQ ww')"), "QQ ww");
    assert_eq!(text("formatDate(date(2026, 5, 5), 'yyyy-Q')"), "2026-Q");
    assert_eq!(text("formatTime(3661, 'H.m')"), "1.m");
    assert_eq!(text("formatTime(0, 'x é 😀')"), "x é 😀");
}

#[test]
fn the_day_turns_at_the_readers_midnight() {
    // 2026-11-15 00:00:00 UTC.
    let midnight = T + 1800.0;
    assert_eq!(clocked("text(today())", midnight - 1.0, 0), "2026-11-14");
    assert_eq!(clocked("text(today())", midnight, 0), "2026-11-15");
    assert_eq!(
        clocked("formatTime(now(), 'HH:mm:ss')", midnight, 0),
        "00:00:00"
    );
    // At +05:30 the reader's midnight is 5.5 hours earlier.
    let east = midnight - 330.0 * 60.0;
    assert_eq!(clocked("text(today())", east - 1.0, 330), "2026-11-14");
    assert_eq!(clocked("text(today())", east, 330), "2026-11-15");
    assert_eq!(clocked("formatTime(now())", east, 330), "00:00");
    // At -03:00 it is 3 hours later.
    let west = midnight + 180.0 * 60.0;
    assert_eq!(clocked("text(today())", west - 1.0, -180), "2026-11-14");
    assert_eq!(clocked("text(today())", west, -180), "2026-11-15");
}

#[test]
fn the_widest_offsets_move_the_day_and_not_the_seconds() {
    // 23:30 UTC on the 14th is 13:30 on the 15th at +14:00 and 11:30 on the 14th at -12:00.
    assert_eq!(clocked("text(today())", T, 840), "2026-11-15");
    assert_eq!(clocked("formatTime(now())", T, 840), "13:30");
    assert_eq!(clocked("text(today())", T, -720), "2026-11-14");
    assert_eq!(clocked("formatTime(now())", T, -720), "11:30");
    for off in (-720..=840).step_by(30) {
        let want = if off >= 30 {
            "2026-11-15"
        } else {
            "2026-11-14"
        };
        assert_eq!(clocked("text(today())", T, off), want, "{off}");
        assert_eq!(clocked("now()", T, off), "1794699000", "{off}");
    }
    // The same instant is two calendar days apart at the two ends.
    assert_eq!(
        clocked("daysBetween('2026-11-14', today())", T + 3600.0, 840),
        "1"
    );
    // A text time of day is shown as written whatever the offset.
    assert_eq!(clocked("formatTime('09:30')", T, 840), "09:30");
}

#[test]
fn a_clock_at_the_ends_of_the_range_or_beyond() {
    assert_eq!(clocked("today()", 1e300, 0), "null");
    assert_eq!(clocked("today()", -1e300, 0), "null");
    assert_eq!(clocked("now()", f64::NAN, 0), "null");
    assert_eq!(clocked("today()", f64::INFINITY, 0), "null");
    assert_eq!(clocked("text(today())", -62_135_596_800.0, 0), "0001-01-01");
    assert_eq!(clocked("today()", -62_135_596_801.0, 0), "null");
    assert_eq!(clocked("text(today())", 253_402_300_799.0, 0), "9999-12-31");
    assert_eq!(clocked("today()", 253_402_300_800.0, 0), "null");
    // A clock record with an offset that is not a number reads as UTC.
    let mut s = BTreeMap::new();
    let mut c = BTreeMap::new();
    c.insert("now".to_string(), Value::Num(T));
    c.insert("offset".to_string(), Value::Num(f64::NAN));
    s.insert(CLOCK.to_string(), Value::map(c));
    let e = parse("text(today())").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        evaluate(&e, &s, Limits::default()).map(|v| v.to_text()),
        Ok("2026-11-14".to_string())
    );
}
