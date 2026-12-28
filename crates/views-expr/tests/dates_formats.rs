// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Dates, times of day and number formats at their edges.

use std::collections::BTreeMap;

use views_expr::{CLOCK, Limits, Value, clock_value, eval_str, format_date, parse_date};

/// 2026-11-14 23:30:00 UTC.
const T: f64 = 1_794_699_000.0;

fn at(src: &str, clock: Option<Value>) -> Result<String, String> {
    let mut scope = BTreeMap::new();
    if let Some(c) = clock {
        scope.insert(CLOCK.to_string(), c);
    }
    eval_str(src, &scope, Limits::default())
        .map(|v| v.to_text())
        .map_err(|e| e.to_string())
}

fn text(src: &str) -> String {
    at(src, None).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn is_null(src: &str) -> bool {
    let scope: BTreeMap<String, Value> = BTreeMap::new();
    eval_str(src, &scope, Limits::default())
        .unwrap_or_else(|e| panic!("{src}: {e}"))
        .is_null()
}

#[test]
fn leap_days_exist_only_in_leap_years() {
    assert_eq!(text("date(2024, 2, 29)"), "2024-02-29");
    assert_eq!(text("date(2000, 2, 29)"), "2000-02-29");
    for src in [
        "date(2026, 2, 29)",
        "date(1900, 2, 29)",
        "date(2100, 2, 29)",
        "date('2023-02-29')",
        "date('1900-02-29')",
        "date(2024, 2, 30)",
        "date(2026, 4, 31)",
    ] {
        assert!(is_null(src), "{src}");
    }
    assert_eq!(text("date('2024-03-01') - 1"), "2024-02-29");
    assert_eq!(text("date('2026-03-01') - 1"), "2026-02-28");
    assert_eq!(text("addDays('2024-02-28', 2)"), "2024-03-01");
    assert_eq!(text("daysBetween('2024-01-01', '2025-01-01')"), "366");
    assert_eq!(text("daysBetween('2100-01-01', '2101-01-01')"), "365");
}

#[test]
fn add_months_clamps_to_the_month_end() {
    for (src, want) in [
        ("addMonths(date('2024-01-31'), 1)", "2024-02-29"),
        ("addMonths(date('2026-01-31'), 1)", "2026-02-28"),
        ("addMonths(date('2026-01-31'), 3)", "2026-04-30"),
        ("addMonths(date('2026-12-31'), 2)", "2027-02-28"),
        ("addMonths(date('2024-02-29'), 12)", "2025-02-28"),
        ("addMonths(date('2024-02-29'), 48)", "2028-02-29"),
        ("addMonths(date('2024-02-29'), -12)", "2023-02-28"),
        ("addMonths(date('2026-03-31'), -1)", "2026-02-28"),
        ("addMonths(date('2026-05-31'), -13)", "2025-04-30"),
        ("addMonths(date('2026-01-15'), -1)", "2025-12-15"),
        ("addMonths(date('2026-12-15'), 1)", "2027-01-15"),
        ("addMonths(date('2026-01-31'), 0)", "2026-01-31"),
        ("addMonths(date('2026-01-31'), 1200)", "2126-01-31"),
        ("addMonths('2026-08-31', 1)", "2026-09-30"),
    ] {
        assert_eq!(text(src), want, "{src}");
    }
    // The clamp is not undone on the way back.
    assert_eq!(
        text("addMonths(addMonths(date('2026-01-31'), 1), -1)"),
        "2026-01-28"
    );
}

#[test]
fn date_text_is_checked() {
    for src in [
        "date('')",
        "date('2024')",
        "date('2024-1')",
        "date('2024-13')",
        "date('2024-01-')",
        "date('24-01')",
        "date('2024-13-01')",
        "date('2024-00-10')",
        "date('2024-01-00')",
        "date('2024-01-32')",
        "date('2024-01-1é')",
        "date('01/02/2024')",
        "date('0000-01-01')",
        "date('10000-01-01')",
        "date('-001-01-01')",
        "date(2026, 0, 1)",
        "date(2026, 13, 1)",
        "date(2026, -1, 1)",
        "date(2026, 1, 0)",
        "date(2026, 1, -1)",
        "date(null)",
        "date(5)",
    ] {
        assert!(is_null(src), "{src}");
    }
    assert_eq!(text("date('0001-01-01')"), "0001-01-01");
    assert_eq!(text("date('9999-12-31')"), "9999-12-31");
    assert_eq!(text("date(' 2024-01-05 ')"), "2024-01-05");
    assert_eq!(text("date('2024-01-05T10:00')"), "2024-01-05");
    // A month written without a day is its first day.
    assert_eq!(text("date('2024-01')"), "2024-01-01");
    assert_eq!(text("formatDate('2027-03', 'MMMM yyyy')"), "March 2027");
    assert_eq!(text("month(' 2027-12 ')"), "12");
    assert_eq!(text("date(date('2026-01-01'))"), "2026-01-01");
    assert_eq!(text("date(text(date(2026, 1, 1)))"), "2026-01-01");
    assert_eq!(parse_date("2026-11-14"), parse_date(" 2026-11-14\n"));
}

#[test]
fn date_parts_and_differences() {
    assert_eq!(text("weekday(date('1970-01-01'))"), "3");
    assert_eq!(text("weekday(date('1969-12-31'))"), "2");
    assert_eq!(text("weekday(date('2000-02-29'))"), "1");
    assert_eq!(text("weekday(date('0001-01-01'))"), "0");
    assert_eq!(text("weekday(date('2026-11-15'))"), "6");
    assert_eq!(text("year(date('0001-01-01'))"), "1");
    assert_eq!(text("month(date('9999-12-31'))"), "12");
    assert_eq!(text("day('2024-02-29')"), "29");
    assert_eq!(text("daysBetween('2026-01-01', '2024-01-01')"), "-731");
    assert_eq!(text("daysBetween('2026-01-01', '2026-01-01')"), "0");
    assert_eq!(text("daysBetween('0001-01-01', '9999-12-31')"), "3652058");
    assert_eq!(text("date('1970-01-01') - date('1969-12-31')"), "1");
    assert_eq!(text("addDays(date('1970-01-01'), -1)"), "1969-12-31");
    assert_eq!(text("addDays(date('2026-12-31'), 1)"), "2027-01-01");
    assert_eq!(text("addDays(date('2026-01-01'), 0.9)"), "2026-01-01");
    // Null in, null out; anything else that is not a date is an error value. A format
    // writes a missing date as a dash.
    for src in ["year(null)", "addDays(null, 1)"] {
        assert!(is_null(src), "{src}");
    }
    assert_eq!(text("formatDate(null)"), "\u{2014}");
    for src in [
        "formatDate('nope')",
        "year(2026)",
        "addMonths(date('2026-01-01'), 'x')",
        "addDays('2026-02-30', 1)",
        "1 + date('2026-03-01')",
    ] {
        assert!(at(src, None).is_err(), "{src}");
    }
}

#[test]
fn date_patterns() {
    assert_eq!(text("formatDate(date('2026-01-05'))"), "Jan 5, 2026");
    assert_eq!(
        text("formatDate(date('2026-01-05'), 'yyyy-MM-dd M d yy EEEE EEE MMMM MMM')"),
        "2026-01-05 1 5 26 Monday Mon January Jan"
    );
    // The longest token is taken first; what is left over is read again.
    assert_eq!(
        text("formatDate(date('2026-05-05'), 'MMMMM ddd yyyyy')"),
        "May5 055 2026y"
    );
    assert_eq!(text("formatDate(date('0009-05-05'), 'yy/yyyy')"), "09/0009");
    assert_eq!(text("formatDate(date('2026-05-05'), '')"), "");
    assert_eq!(
        text("formatDate(date('2026-05-05'), 'é✓ (yy) 日')"),
        "é✓ (26) 日"
    );
    assert_eq!(text("formatDate(date('2026-05-05'), 7)"), "7");
    assert_eq!(text("formatDate('2026-12-31', 'EEEE')"), "Thursday");
    // Any text is a pattern: none panics, whatever falls between the tokens.
    let day = parse_date("2024-02-29").unwrap_or_default();
    let bits = [
        "y", "M", "d", "E", "é", "✓", "\u{0301}", "'", "\\", "{", "\0", " ",
    ];
    for a in bits {
        for b in bits {
            for c in bits {
                let pattern = format!("{a}{b}{c}{a}{a}");
                assert!(!format_date(day, &pattern).is_empty(), "{pattern:?}");
            }
        }
    }
}

#[test]
fn time_of_day_patterns() {
    let utc = || Some(clock_value(T, 0));
    let t = |src: &str| at(src, utc()).unwrap_or_else(|e| panic!("{src}: {e}"));
    assert_eq!(t("formatTime(now())"), "23:30");
    assert_eq!(
        t("formatTime(now(), 'h:mm:ss a HH H hh')"),
        "11:30:00 PM 23 23 11"
    );
    assert_eq!(t("formatTime(0, 'h a H')"), "12 AM 0");
    assert_eq!(t("formatTime(43200, 'h a')"), "12 PM");
    assert_eq!(t("formatTime(43199, 'hh:mm:ss a')"), "11:59:59 AM");
    assert_eq!(t("formatTime(86399.999, 'HH:mm:ss')"), "23:59:59");
    assert_eq!(t("formatTime(86400, 'HH:mm:ss')"), "00:00:00");
    assert_eq!(t("formatTime(-1, 'HH:mm:ss')"), "23:59:59");
    assert_eq!(t("formatTime(3661, 'H.mm.ss é✓')"), "1.01.01 é✓");
    assert_eq!(t("formatTime(0, '')"), "");
    assert_eq!(t("formatTime(pow(10, 400), 'HH:mm:ss')"), "00:00:00");
    assert_eq!(t("formatTime(null)"), "\u{2014}");
    assert_eq!(t("formatTime(sqrt(-1))"), "\u{2014}");
    // Without a clock the offset is zero.
    assert_eq!(text("formatTime(3600, 'HH:mm')"), "01:00");
    // The reader's offset moves the time and wraps around midnight both ways.
    let shifted = |src: &str, off: i32| at(src, Some(clock_value(T, off))).unwrap_or_default();
    assert_eq!(shifted("formatTime(now(), 'HH:mm')", -330), "18:00");
    assert_eq!(shifted("formatTime(now(), 'HH:mm')", 45), "00:15");
    assert_eq!(shifted("formatTime(0, 'HH:mm')", -1), "23:59");
    assert_eq!(shifted("formatTime(0, 'HH:mm')", i32::MAX), "02:07");
    assert_eq!(shifted("formatTime(0, 'HH:mm')", i32::MIN), "21:52");
    // Text a picker stores is shown as written, whatever the reader's offset.
    assert_eq!(shifted("formatTime('14:05', 'h:mm a')", -330), "2:05 PM");
    assert_eq!(shifted("formatTime('2027-03-14T09:30')", 600), "09:30");
    assert_eq!(
        text("formatTime('2027-03-14 00:07:59', 'h:mm:ss a')"),
        "12:07:00 AM"
    );
    assert_eq!(text("formatTime('9pm')"), "21:00");
    assert!(at("formatTime('soon')", None).is_err());
    assert!(at("formatTime('2027-03-14')", None).is_err());
}

#[test]
fn today_follows_the_clock() {
    let today = |now: f64, off: i32| at("today()", Some(clock_value(now, off)));
    assert_eq!(today(T, 0).as_deref(), Ok("2026-11-14"));
    assert_eq!(today(T, 30).as_deref(), Ok("2026-11-15"));
    assert_eq!(today(T, 29).as_deref(), Ok("2026-11-14"));
    assert_eq!(today(0.0, 0).as_deref(), Ok("1970-01-01"));
    assert_eq!(today(-0.5, 0).as_deref(), Ok("1969-12-31"));
    assert_eq!(today(0.0, -1).as_deref(), Ok("1969-12-31"));
    assert_eq!(today(86_399.0, 1).as_deref(), Ok("1970-01-02"));
    // A clock that is not a finite number is no clock.
    assert_eq!(today(f64::INFINITY, 0).as_deref(), Ok(""));
    assert_eq!(today(f64::NAN, 0).as_deref(), Ok(""));
    assert_eq!(
        at("now()", Some(clock_value(f64::NAN, 0))).as_deref(),
        Ok("")
    );
    assert_eq!(at("today()", Some(Value::Num(5.0))).as_deref(), Ok(""));
    assert_eq!(at("today()", None).as_deref(), Ok(""));
    assert_eq!(
        at(
            "daysBetween(today(), '2026-12-25')",
            Some(clock_value(T, 0))
        )
        .as_deref(),
        Ok("41")
    );
}

#[test]
fn lengths_of_time() {
    for (src, want) in [
        ("duration(0)", "0:00"),
        ("duration(0.5)", "0:00"),
        ("duration(59.999)", "0:59"),
        ("duration(60)", "1:00"),
        ("duration(3599)", "59:59"),
        ("duration(3600)", "1:00:00"),
        ("duration(86400)", "24:00:00"),
        ("duration(359999999)", "99999:59:59"),
        ("duration(360000000)", "99999:59:59"),
        ("duration(pow(10, 300))", "99999:59:59"),
        ("duration(-pow(10, 300))", "0:00"),
        ("duration(pow(10, 400))", "0:00"),
        ("duration(-0.5)", "0:00"),
    ] {
        assert_eq!(text(src), want, "{src}");
    }
    assert!(is_null("duration(null)"));
    assert!(at("duration('90')", None).is_err());
}

#[test]
fn grouped_numbers() {
    for (src, want) in [
        ("number(0)", "0"),
        ("number(999)", "999"),
        ("number(1000)", "1,000"),
        ("number(-999)", "-999"),
        ("number(-1234567.891, 2)", "-1,234,567.89"),
        ("number(999.9995, 3)", "1,000.000"),
        ("number(999999.6)", "1,000,000"),
        ("number(-999.6)", "-1,000"),
        ("number(-0.4)", "0"),
        ("number(-0.004, 2)", "0.00"),
        ("number(-0.006, 2)", "-0.01"),
        ("number(1234.5678, 2.9)", "1,234.57"),
        ("number(5, 99)", "5.0000000000"),
        ("number(5.67, -3)", "6"),
        ("number(5.67, 'x')", "6"),
        ("number(0.1 + 0.2, 10)", "0.3000000000"),
        ("number(pow(10, 21), 2)", "1,000,000,000,000,000,000,000.00"),
        ("number(pow(10, 400))", "∞"),
        ("number(-pow(10, 400), 2)", "-∞"),
        ("number(pow(10, 400) * 0)", "\u{2014}"),
    ] {
        assert_eq!(text(src), want, "{src}");
    }
    assert_eq!(
        text("number(null)"),
        "\u{2014}",
        "a missing number is a dash"
    );
    assert!(at("number('12')", None).is_err());
}

#[test]
fn currency_and_percent() {
    for (src, want) in [
        ("currency(0)", "$0.00"),
        ("currency(-0.001)", "$0.00"),
        ("currency(-0.006)", "-$0.01"),
        ("currency(-1234.5)", "-$1,234.50"),
        ("currency(999.996)", "$1,000.00"),
        ("currency(5, 'jpy')", "¥5"),
        ("currency(1000.6, 'JPY')", "¥1,001"),
        ("currency(5.26, 'JPY', 1)", "¥5.3"),
        ("currency(1234.5, 'chf')", "CHF 1,234.50"),
        ("currency(-1234.5, 'chf')", "-CHF 1,234.50"),
        ("currency(1234567.891, 'inr')", "₹1,234,567.89"),
        ("currency(2, 'cad')", "CA$2.00"),
        ("currency(2, 'Aud')", "A$2.00"),
        ("currency(2, 'gbp', 0)", "£2"),
        ("currency(3, 'xyz')", "XYZ 3.00"),
        ("currency(-0.001, 'XYZ')", "XYZ 0.00"),
        ("currency(5, 'USD', 99)", "$5.0000000000"),
        ("currency(5.67, 'USD', -3)", "$6"),
        ("currency(1, 'usd', 'x')", "$1.00"),
        ("currency(pow(10, 400))", "$∞"),
        ("percent(0)", "0%"),
        ("percent(1)", "100%"),
        ("percent(0.256)", "26%"),
        ("percent(-0.256, 1)", "-25.6%"),
        ("percent(-0.00001)", "0%"),
        ("percent(0.99999, 2)", "100.00%"),
        ("percent(12.345, 1)", "1,234.5%"),
        ("percent(0.5, 99)", "50.0000000000%"),
        ("percent(pow(10, 400))", "∞%"),
    ] {
        assert_eq!(text(src), want, "{src}");
    }
    assert_eq!(text("currency(null)"), "\u{2014}");
    assert_eq!(text("percent(null)"), "\u{2014}");
    assert_eq!(text("currency(sqrt(-1), 'EUR')"), "\u{2014}");
    assert!(at("currency('5')", None).is_err());
    assert!(at("percent(1, 2, 3)", None).is_err());
}

#[test]
fn compact_numbers() {
    for (src, want) in [
        ("compact(0)", "0"),
        ("compact(-0.04)", "0"),
        ("compact(0.05)", "0.1"),
        ("compact(999)", "999"),
        ("compact(999.94)", "999.9"),
        ("compact(1000)", "1K"),
        ("compact(-1000)", "-1K"),
        ("compact(1049)", "1K"),
        ("compact(1051)", "1.1K"),
        ("compact(-1500)", "-1.5K"),
        ("compact(999949)", "999.9K"),
        ("compact(1000000)", "1M"),
        ("compact(2500000)", "2.5M"),
        ("compact(1000000000)", "1B"),
        ("compact(-7400000000)", "-7.4B"),
        ("compact(1000000000000)", "1T"),
        ("compact(pow(10, 400) * 0)", "\u{2014}"),
    ] {
        assert_eq!(text(src), want, "{src}");
    }
    assert_eq!(text("compact(null)"), "\u{2014}");
    assert!(at("compact('1200')", None).is_err());
}
