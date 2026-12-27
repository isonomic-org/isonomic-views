// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rounding, number formats, reading numbers from text and aggregates with nulls.

use std::collections::BTreeMap;

use views_expr::{Limits, Value, compact, currency, eval_str, grouped, percent};

fn ev(src: &str) -> Result<Value, String> {
    let scope: BTreeMap<String, Value> = BTreeMap::new();
    eval_str(src, &scope, Limits::default()).map_err(|e| e.to_string())
}

fn text(src: &str) -> String {
    ev(src).unwrap_or_else(|e| panic!("{src}: {e}")).to_text()
}

#[test]
fn infinite_numbers_keep_their_sign_and_symbol() {
    assert_eq!(compact(f64::INFINITY), "∞");
    assert_eq!(compact(f64::NEG_INFINITY), "-∞");
    assert_eq!(compact(f64::NAN), "\u{2014}", "never NaN");
    assert_eq!(currency(f64::NEG_INFINITY, "USD", None), "-$∞");
    assert_eq!(currency(f64::INFINITY, "XYZ", None), "XYZ ∞");
    assert_eq!(text("compact(-pow(10, 400))"), "-∞");
    assert_eq!(text("currency(-pow(10, 400))"), "-$∞");
}

#[test]
fn formats_round_half_away_from_zero() {
    assert_eq!(grouped(2.5, 0), "3");
    assert_eq!(grouped(0.5, 0), "1");
    assert_eq!(grouped(-2.5, 0), "-3");
    assert_eq!(grouped(0.125, 2), "0.13");
    assert_eq!(grouped(1234.5, 0), "1,235");
    assert_eq!(grouped(999.5, 0), "1,000");
    assert_eq!(currency(0.125, "USD", None), "$0.13");
    assert_eq!(currency(2.5, "JPY", None), "¥3");
    assert_eq!(percent(0.125, 0), "13%");
    assert_eq!(percent(0.0625, 1), "6.3%");
    assert_eq!(percent(0.285, 0), "29%");
    assert_eq!(percent(1.005, 0), "101%");
    assert_eq!(percent(-0.285, 0), "-29%");
    assert_eq!(percent(-0.001, 0), "0%");
    assert_eq!(percent(12.0, 0), "1,200%");
    assert_eq!(text("percent(0.285)"), "29%");
    assert_eq!(text("percent(-pow(10, 400))"), "-∞%");
    // The number as it is written is rounded, not the binary value just below it.
    assert_eq!(grouped(1.005, 2), "1.01");
    assert_eq!(grouped(1.45, 1), "1.5");
    assert_eq!(grouped(2.675, 2), "2.68");
}

#[test]
fn round_and_number_agree() {
    for (x, d) in [
        (2.5, 0),
        (-2.5, 0),
        (0.125, 2),
        (1.005, 2),
        (0.285, 2),
        (2.675, 2),
    ] {
        let rounded = text(&format!("number(round({x}, {d}), {d})"));
        assert_eq!(rounded, text(&format!("number({x}, {d})")), "{x} to {d}");
    }
    assert_eq!(text("round(2.5)"), "3");
    assert_eq!(text("round(0.125, 2)"), "0.13");
    assert_eq!(text("round(0.15, 1)"), "0.2");
    assert_eq!(text("round(1.45, 1)"), "1.5");
    assert_eq!(text("round(4.35, 1)"), "4.4");
    assert_eq!(text("round(2.675, 2)"), "2.68");
    assert_eq!(text("round(1.005, 2)"), "1.01");
    assert_eq!(text("round(-1.45, 1)"), "-1.5");
    assert_eq!(text("number(1.45, 1)"), "1.5");
    assert_eq!(text("number(0.15, 1)"), "0.2");
    assert_eq!(text("round(-0.125, 2)"), "-0.13");
}

#[test]
fn rounding_a_large_number_keeps_it_finite() {
    assert_eq!(
        ev("round(pow(10, 308), 2) == pow(10, 308)"),
        Ok(Value::Bool(true))
    );
    assert_eq!(
        ev("round(pow(10, 300), 10) == pow(10, 300)"),
        Ok(Value::Bool(true))
    );
    assert_eq!(
        ev("round(-pow(10, 308), 10) == -pow(10, 308)"),
        Ok(Value::Bool(true))
    );
    assert_eq!(text("round(pow(10, 400), 2)"), "∞");
}

#[test]
fn num_of_text_that_is_not_a_number_is_null() {
    for src in [
        "num('NaN')",
        "num('nan')",
        "num('inf')",
        "num('-inf')",
        "num('infinity')",
        "num('+Infinity')",
        "num('1e400')",
        "num('abc')",
    ] {
        assert_eq!(ev(src), Ok(Value::Null), "{src}");
    }
    assert_eq!(ev("num(' 1,234.5 ')"), Ok(Value::Num(1234.5)));
    assert_eq!(ev("num('-2e3')"), Ok(Value::Num(-2000.0)));
    assert_eq!(ev("num('.5')"), Ok(Value::Num(0.5)));
}

#[test]
fn a_null_among_several_values_is_skipped_wherever_it_stands() {
    assert_eq!(ev("min(3, null)"), Ok(Value::Num(3.0)));
    assert_eq!(ev("min(null, 3)"), Ok(Value::Num(3.0)));
    assert_eq!(ev("max(null, 3)"), Ok(Value::Num(3.0)));
    assert_eq!(ev("max(null, 3, null, 5)"), Ok(Value::Num(5.0)));
    assert_eq!(ev("avg(4, null)"), Ok(Value::Num(4.0)));
    assert_eq!(ev("avg(null, 4)"), Ok(Value::Num(4.0)));
    assert_eq!(ev("min(null, null)"), Ok(Value::Null));
    assert_eq!(ev("avg(null)"), Ok(Value::Null));
    assert_eq!(ev("min(null)"), Ok(Value::Null));
}

#[test]
fn merge_names_the_argument_that_is_not_a_record() {
    assert_eq!(
        ev("merge({a: 1}, 5)"),
        Err("merge does not accept number".into())
    );
    assert_eq!(
        ev("merge(5, {a: 1})"),
        Err("merge does not accept number".into())
    );
    assert_eq!(
        ev("merge('x', {a: 1})"),
        Err("merge does not accept text".into())
    );
    assert_eq!(text("merge({a: 1}, {b: 2}).b"), "2");
}
