// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which values count as true, what division by zero gives, and how values of different
//! kinds compare.

use views_expr::{Empty, ErrorKind, Limits, Value, evaluate, parse};

fn run(src: &str) -> Result<Value, ErrorKind> {
    let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    evaluate(&e, &Empty, Limits::default()).map_err(|e| e.kind)
}

fn ev(src: &str) -> Value {
    run(src).unwrap_or_else(|e| panic!("{src}: {e:?}"))
}

#[test]
fn the_truthiness_table() {
    for (v, truthy) in [
        ("null", false),
        ("false", false),
        ("true", true),
        ("0", false),
        ("-0", false),
        ("sqrt(-1)", false),
        ("1", true),
        ("-1", true),
        ("0.0001", true),
        ("pow(10, 400)", true),
        ("''", false),
        ("' '", true),
        ("'0'", true),
        ("'false'", true),
        ("[]", false),
        ("[0]", true),
        ("[null]", true),
        ("{}", false),
        ("{a: null}", true),
        ("date(1970, 1, 1)", true),
    ] {
        // Every place that tests a condition reads the same table.
        assert_eq!(ev(&format!("!({v})")), Value::Bool(!truthy), "!{v}");
        assert_eq!(
            ev(&format!("({v}) ? 1 : 2")),
            Value::Num(if truthy { 1.0 } else { 2.0 }),
            "{v} ?"
        );
        assert_eq!(
            ev(&format!("if({v}, 1, 2)")),
            Value::Num(if truthy { 1.0 } else { 2.0 }),
            "if {v}"
        );
        assert_eq!(ev(&format!("({v}) && true")), Value::Bool(truthy), "{v} &&");
        assert_eq!(
            ev(&format!("({v}) || false")),
            Value::Bool(truthy),
            "{v} ||"
        );
        assert_eq!(
            ev(&format!("count([{v}], x => x)")),
            Value::Num(if truthy { 1.0 } else { 0.0 }),
            "count {v}"
        );
    }
}

#[test]
fn and_or_give_a_boolean_and_stop_early() {
    assert_eq!(ev("'a' && 'b'"), Value::Bool(true));
    assert_eq!(ev("0 || ''"), Value::Bool(false));
    assert_eq!(ev("false && 1 / 0 > 0"), Value::Bool(false));
    assert_eq!(ev("true || 1 / 0 > 0"), Value::Bool(true));
    // `??` keeps the value, and only null falls through.
    assert_eq!(ev("0 ?? 5"), Value::Num(0.0));
    assert_eq!(ev("'' ?? 'x'"), Value::str(""));
    assert_eq!(ev("null ?? 'x'"), Value::str("x"));
}

#[test]
fn dividing_by_zero_is_a_math_error() {
    for src in ["1 / 0", "0 / 0", "-1 / 0", "1 % 0", "0 % 0", "1 / -0"] {
        assert_eq!(run(src), Err(ErrorKind::Math), "{src}");
    }
    assert_eq!(ev("null / 0"), Value::Null);
    assert_eq!(ev("0 / 5"), Value::Num(0.0));
    // Other arithmetic follows floating point: it may give infinity or NaN.
    assert_eq!(ev("pow(10, 400)"), Value::Num(f64::INFINITY));
    assert!(ev("sqrt(-1)").as_num().is_some_and(f64::is_nan));
    assert_eq!(ev("text(pow(10, 400))"), Value::str("∞"));
}

#[test]
fn equality_never_converts() {
    for (src, want) in [
        ("null == false", false),
        ("null == 0", false),
        ("null == ''", false),
        ("null == null", true),
        ("0 == false", false),
        ("1 == true", false),
        ("1 == '1'", false),
        ("'' == false", false),
        ("[] == {}", false),
        ("[1, 2] == [1, 2]", true),
        ("{a: 1} == {a: 1}", true),
        ("date(2026, 1, 1) == '2026-01-01'", false),
        ("date(2026, 1, 1) == date('2026-01-01')", true),
        ("sqrt(-1) == sqrt(-1)", false),
        ("0 == -0", true),
    ] {
        assert_eq!(ev(src), Value::Bool(want), "{src}");
        let ne = src.replace("==", "!=");
        assert_eq!(ev(&ne), Value::Bool(!want), "{ne}");
    }
}

#[test]
fn ordering_needs_two_values_of_one_kind() {
    for (src, want) in [
        ("1 < 2", true),
        ("'a' < 'b'", true),
        ("'B' < 'a'", true),
        ("'10' < '9'", true),
        ("false < true", true),
        ("date(2026, 1, 1) < date(2026, 1, 2)", true),
        ("pow(10, 400) > 1", true),
    ] {
        assert_eq!(ev(src), Value::Bool(want), "{src}");
    }
    // Mixed kinds, null and NaN have no order: the comparison is a type error.
    for src in [
        "1 < '2'",
        "'a' > 1",
        "true < 1",
        "date(2026, 1, 1) < '2026-02-01'",
        "null < 1",
        "1 >= null",
        "null <= null",
        "[1] < [2]",
        "{} > {}",
        "sqrt(-1) < 1",
    ] {
        assert_eq!(run(src), Err(ErrorKind::Type), "{src}");
    }
}
