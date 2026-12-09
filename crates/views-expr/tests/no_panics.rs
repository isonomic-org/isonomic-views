// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sorting keys of mixed kinds and dates far out of range give a value, never a panic, the same
//! in every build.

use std::collections::BTreeMap;

use views_expr::{Limits, Value, clock_value, eval_str};

fn ev(src: &str) -> Value {
    eval_str(src, &BTreeMap::new(), Limits::default()).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(src: &str) -> String {
    ev(src).to_text()
}

/// Given lists of 21 to 200 items whose keys mix numbers, text, null and NaN, when they are
/// sorted either way, then the sort gives every item back.
#[test]
fn sorting_keys_of_mixed_kinds_never_panics() {
    for n in [21, 50, 200] {
        for key in [
            "i % 3 == 0 ? 'a' : (i * 37) % 101",
            "i % 4 == 0 ? null : (i * 37) % 101",
            "i % 5 == 0 ? num('NaN') : (i * 37) % 101",
            "i % 2 == 0 ? true : i % 3 == 0 ? [i] : 'x' + i",
            "i % 7 == 0 ? date('2026-01-01') : i % 3 == 0 ? null : -i",
        ] {
            for desc in ["false", "true"] {
                let src = format!("len(sortBy(range({n}), i => {key}, {desc}))");
                assert_eq!(text(&src), n.to_string(), "{src}");
            }
        }
    }
}

/// Given keys of several kinds, when they are sorted, then numbers come first, then text, and a
/// missing key (null or NaN) comes last whichever way the list is sorted.
#[test]
fn mixed_keys_sort_by_kind_with_missing_keys_last() {
    let keyed = "[{k: 'b'}, {k: 2}, {k: null}, {k: 'a'}, {k: 1}, {k: num('NaN')}, {}]";
    let up = format!("join(map(sortBy({keyed}, x => x.k), x => x.k ?? '-'), ',')");
    assert_eq!(text(&up), "1,2,a,b,-,NaN,-");
    let down = format!("join(map(sortBy({keyed}, x => x.k, true), x => x.k ?? '-'), ',')");
    assert_eq!(text(&down), "b,a,2,1,-,NaN,-");
}

/// Given years, day counts and month counts far out of range, when dates are made from them,
/// then each gives null and none panics.
#[test]
fn dates_far_out_of_range_are_null() {
    for src in [
        "date(pow(10, 18), 1, 1)",
        "date(-pow(10, 18), 1, 1)",
        "date(0, 1, 1)",
        "date(10000, 1, 1)",
        "date(num('NaN'), 1, 1)",
        "addDays(date('2026-01-01'), pow(10, 19))",
        "addDays(date('2026-01-01'), -pow(10, 19))",
        "addDays(date('2026-01-01'), num('inf'))",
        "addDays(date('2026-01-01'), num('NaN'))",
        "date('2026-01-01') + pow(10, 19)",
        "date('2026-01-01') - pow(10, 19)",
        "addMonths(date('2026-01-01'), pow(10, 19))",
        "addMonths(date('2026-01-01'), -pow(10, 19))",
        "addMonths(date('2026-01-01'), num('NaN'))",
        "addDays(date('9999-12-31'), 1)",
        "addDays(date('0001-01-01'), -1)",
        "addMonths(date('9999-12-01'), 1)",
    ] {
        assert_eq!(ev(src), Value::Null, "{src}");
    }
}

/// Given dates at the ends of the range, when days between them are counted and they are read,
/// then the numbers are right and nothing panics.
#[test]
fn dates_at_the_ends_of_the_range_still_work() {
    assert_eq!(
        text("daysBetween(date('0001-01-01'), date('9999-12-31'))"),
        "3652058"
    );
    assert_eq!(text("date('9999-12-31') - date('0001-01-01')"), "3652058");
    assert_eq!(text("year(addDays(date('9999-12-30'), 1))"), "9999");
    assert_eq!(text("addMonths(date('0001-03-31'), -1)"), "0001-02-28");
    assert_eq!(text("date(9999, 12, 31)"), "9999-12-31");
    assert_eq!(text("date(9999.5, 12, 31)"), "9999-12-31");
    assert_eq!(text("date(2026.5, 1.5, 1.9)"), "2026-01-01");
}

/// Given a host clock far out of range, when `today()` is read, then it is null.
#[test]
fn today_from_a_clock_far_out_is_null() {
    for seconds in [1e300, -1e300, f64::MAX] {
        let mut scope = BTreeMap::new();
        scope.insert(views_expr::CLOCK.to_string(), clock_value(seconds, 0));
        let v = eval_str("today()", &scope, Limits::default()).expect("today");
        assert_eq!(v, Value::Null, "{seconds}");
    }
}
