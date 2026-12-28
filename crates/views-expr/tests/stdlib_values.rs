// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Standard functions on unusual values: numbers that are not numbers, dates outside the
//! calendar, sorting, and what an evaluator keeps between calls.

use std::collections::BTreeMap;

use views_expr::{ErrorKind, Evaluator, Limits, Value, evaluate, parse};

fn scope() -> BTreeMap<String, Value> {
    let mut m = BTreeMap::new();
    m.insert(
        "a".to_string(),
        Value::from_json(&serde_json::json!({"x": 1, "y": 2})),
    );
    m.insert(
        "xs".to_string(),
        Value::from_json(&serde_json::json!([3, 1, 2])),
    );
    m
}

fn run(src: &str) -> Result<Value, ErrorKind> {
    let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    evaluate(&e, &scope(), Limits::default()).map_err(|e| e.kind)
}

fn ev(src: &str) -> Value {
    run(src).unwrap_or_else(|k| panic!("{src}: {k:?}"))
}

fn text(src: &str) -> String {
    ev(src).to_text()
}

#[test]
fn numbers_that_are_not_numbers() {
    // sqrt(-1) is not a number, pow(0, -1) is infinite; neither is an error or a panic.
    assert_eq!(text("sqrt(-1)"), "NaN");
    assert_eq!(text("pow(0, -1)"), "∞");
    assert_eq!(text("0 - pow(0, -1)"), "-∞");
    assert_eq!(text("abs(0 - pow(0, -1))"), "∞");
    assert_eq!(text("floor(sqrt(-1))"), "NaN");
    assert_eq!(text("round(sqrt(-1), 2)"), "NaN");
    assert_eq!(ev("if(sqrt(-1), 'yes', 'no')"), Value::str("no"));
    assert_eq!(text("clamp(5, 0, pow(0, -1))"), "5");
    assert_eq!(text("clamp(pow(0, -1), 0, 10)"), "10");
    assert_eq!(text("number(sqrt(-1))"), "\u{2014}");
    assert_eq!(text("number(pow(0, -1), 2)"), "∞");
    assert_eq!(text("compact(sqrt(-1))"), "\u{2014}");
    assert_eq!(text("duration(sqrt(-1))"), "0:00");
    assert_eq!(text("duration(pow(0, -1))"), "0:00");
    assert_eq!(text("duration(pow(10, 300))"), "99999:59:59");
    assert_eq!(text("formatTime(sqrt(-1))"), "\u{2014}");
    assert_eq!(text("repeat('a', sqrt(-1))"), "");
    assert_eq!(text("repeat('a', pow(0, -1))"), "");
    assert_eq!(text("padStart('a', sqrt(-1), 'x')"), "a");
    assert_eq!(text("plural(sqrt(-1), 'seat', 'seats')"), "\u{2014} seats");
    assert_eq!(text("len(range(2.5))"), "3");
    // Digits are held to 0..10 whatever is asked for.
    assert_eq!(text("round(2.5)"), "3");
    assert_eq!(text("round(-2.5)"), "-3");
    assert_eq!(text("round(1234.5678, 2)"), "1234.57");
    assert_eq!(text("round(1234.5678, -2)"), "1235");
    assert_eq!(text("round(0.123456789012, 99)"), "0.123456789");
    assert_eq!(text("number(1, 99)"), "1.0000000000");
    assert_eq!(text("number(1.5, -3)"), "2");
    assert_eq!(text("percent(0.5, sqrt(-1))"), "50%");
    assert_eq!(text("currency(-0.001)"), "$0.00");
    assert_eq!(text("percent(-0.00001, 1)"), "0.0%");
    assert_eq!(
        text("clamp(5, 10, 20) + clamp(25, 10, 20) + clamp(15, 10, 20)"),
        "45"
    );
    assert_eq!(text("num('  1,234.5 ')"), "1234.5");
    assert_eq!(text("num('-1e3')"), "-1000");
    assert_eq!(ev("num(true)"), Value::Num(1.0));
    assert_eq!(ev("num(false)"), Value::Num(0.0));
    for src in [
        "num('')",
        "num('abc')",
        "num('1 2')",
        "num([1])",
        "num({a: 1})",
        "num('12px')",
    ] {
        assert_eq!(ev(src), Value::Null, "{src}");
    }
}

#[test]
fn dates_outside_the_calendar_are_missing() {
    for src in [
        "date(2026, 0, 1)",
        "date(2026, 13, 1)",
        "date(2026, 2, 29)",
        "date(2026, 4, 31)",
        "date(2026, 1, 0)",
        "date(2026, -1, 1)",
        "date(2026, 1, -1)",
        "date(2026, 1, 100000000000000000000)",
        "date(2026, sqrt(-1), 1)",
        "date('2026-02-30')",
        "date('2026-13-01')",
        "date('')",
        "date('yesterday')",
        "date(5)",
        "date(true)",
        "date([2026, 1, 1])",
    ] {
        assert_eq!(ev(src), Value::Null, "{src}");
    }
    assert_eq!(text("date(2024, 2, 29)"), "2024-02-29");
    assert_eq!(text("date(date('2026-03-01'))"), "2026-03-01");
    assert_eq!(text("addMonths(date('2024-01-31'), 1)"), "2024-02-29");
    assert_eq!(text("addMonths(date('2024-03-31'), -1)"), "2024-02-29");
    assert_eq!(text("addMonths(date('2026-01-15'), -13)"), "2024-12-15");
    assert_eq!(text("addDays('2026-12-31', 1)"), "2027-01-01");
    assert_eq!(
        text("addDays(addDays('2026-03-01', -400), 400)"),
        "2026-03-01"
    );
    assert_eq!(text("daysBetween('2026-03-01', '2026-02-28')"), "-1");
    assert_eq!(text("daysBetween('2024-02-28', '2024-03-01')"), "2");
    assert_eq!(
        text("year('1970-01-01') + month('1970-01-01') + day('1970-01-01')"),
        "1972"
    );
    assert_eq!(text("weekday('1970-01-01')"), "3");
    assert_eq!(text("weekday(addDays('1970-01-01', -1))"), "2");
}

#[test]
fn an_evaluator_is_clean_after_an_error() {
    let s = scope();
    let mut evaluator = Evaluator::new(&s, Limits::default());
    // The lambda fails halfway through the list: its parameter must not stay in scope.
    let failing = parse("map(xs, (item, at) => at == 1 ? nope(item) : item)").unwrap();
    assert_eq!(
        evaluator.eval(&failing).unwrap_err().kind,
        ErrorKind::Function
    );
    for name in ["item", "at"] {
        let e = parse(name).unwrap();
        assert_eq!(evaluator.eval(&e).unwrap_err().kind, ErrorKind::Name);
    }
    // A parameter hides an outer name only inside its own function, at any depth.
    assert_eq!(
        text("join(map(xs, xs => sum(map([xs, xs], xs => xs * 2))), ',') + '|' + len(xs)"),
        "12,4,8|3"
    );
    // The same call gives the same answer however often it is made.
    let e = parse("join(sortBy(unique(xs + xs), x => x, true), '')").unwrap();
    for _ in 0..50 {
        assert_eq!(evaluator.eval(&e).unwrap().to_text(), "321");
    }
}

#[test]
fn sorting_keeps_every_item() {
    assert_eq!(text("sortBy(xs, x => x)"), "1, 2, 3");
    assert_eq!(text("sortBy(xs, x => x, true)"), "3, 2, 1");
    assert_eq!(text("sortBy(xs, x => x, false)"), "1, 2, 3");
    assert_eq!(text("sortBy(xs, x => x, null)"), "1, 2, 3");
    assert_eq!(text("sortBy(xs, x => 0 - x)"), "3, 2, 1");
    assert_eq!(text("sortBy(['b', 'C', 'a'], x => lower(x))"), "a, b, C");
    // Equal keys keep the order they came in, and the source is not reordered.
    assert_eq!(
        text("sortBy(['bb', 'a', 'cc', 'd'], x => len(x))"),
        "a, d, bb, cc"
    );
    assert_eq!(
        text("join(sortBy(xs, x => x), '') + join(xs, '')"),
        "123312"
    );
    assert_eq!(text("len(sortBy(range(1000), i => i % 10))"), "1000");
    assert_eq!(text("first(sortBy(range(1000), i => 0 - i))"), "999");
}
