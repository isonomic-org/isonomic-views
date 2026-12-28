// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A chart's records at their edges: what is left out and why, a pie's slices below zero and
//! its folded tail, scatter sizes, and the point nearest the pointer.

use views_runtime::{
    MAX_SLICES, OTHER, Value, chart_data, chart_is_empty, nearest, sizes_of, tidy,
};

fn rec(k: &str, v: Value) -> Value {
    Value::map(
        [("k".to_string(), Value::str(k)), ("v".to_string(), v)]
            .into_iter()
            .collect(),
    )
}

fn keyless(k: &str) -> Value {
    Value::map([("k".to_string(), Value::str(k))].into_iter().collect())
}

#[test]
fn records_without_a_number_are_left_out_and_counted() {
    let rows = vec![
        rec("a", Value::Num(1.0)),
        rec("b", Value::Null),
        rec("c", Value::str("x")),
        keyless("d"),
        rec("e", Value::Num(-2.0)),
    ];
    let mut d = chart_data(&rows, "k", &Value::str("v"));
    let t = tidy(&mut d, &rows, "pie");
    assert_eq!(d.labels, ["a", "e"]);
    assert_eq!(t.skipped, 3);
    assert_eq!(
        t.problem().as_deref(),
        Some("3 records without a number left out; 1 slice below zero drawn as nothing")
    );
}

/// Null and missing values are gaps a bar, line, area or heat map chart keeps in place; text
/// that is no number is still left out.
#[test]
fn nulls_are_gaps_in_place() {
    let rows = vec![
        rec("a", Value::Num(1.0)),
        rec("b", Value::Null),
        rec("c", Value::str("x")),
        keyless("d"),
        rec("e", Value::Num(-2.0)),
    ];
    for kind in ["bar", "line", "area", "heatmap"] {
        let mut d = chart_data(&rows, "k", &Value::str("v"));
        let t = tidy(&mut d, &rows, kind);
        assert_eq!(d.labels, ["a", "b", "d", "e"], "{kind}");
        assert_eq!(d.series[0].values, [Some(1.0), None, None, Some(-2.0)]);
        assert_eq!(
            t.problem().as_deref(),
            Some("1 record without a number left out")
        );
    }
    // Only gaps is nothing to draw.
    let blank = vec![rec("a", Value::Null), keyless("b")];
    let mut d = chart_data(&blank, "k", &Value::str("v"));
    tidy(&mut d, &blank, "line");
    assert!(chart_is_empty(&d, "line"));
}

#[test]
fn radar_radial_and_funnel_values_below_zero_are_nothing() {
    let rows = vec![rec("a", Value::Num(3.0)), rec("b", Value::Num(-1.0))];
    for kind in ["radar", "radial", "funnel"] {
        let mut d = chart_data(&rows, "k", &Value::str("v"));
        let t = tidy(&mut d, &rows, kind);
        assert_eq!(d.series[0].values, [Some(3.0), Some(0.0)]);
        assert_eq!(
            t.problem().as_deref(),
            Some("1 value below zero drawn as nothing")
        );
    }
}

#[test]
fn a_field_no_record_has_is_named_not_counted() {
    let rows = vec![rec("a", Value::Num(1.0))];
    let mut d = chart_data(&rows, "k", &Value::str("nope"));
    let t = tidy(&mut d, &rows, "line");
    assert!(chart_is_empty(&d, "line"));
    assert_eq!(
        t.problem().as_deref(),
        Some("no record has the field 'nope'")
    );
}

#[test]
fn a_pie_draws_slices_below_zero_as_nothing() {
    let rows: Vec<Value> = [5.0, -2.0, 3.0]
        .iter()
        .enumerate()
        .map(|(i, v)| rec(&i.to_string(), Value::Num(*v)))
        .collect();
    let mut d = chart_data(&rows, "k", &Value::str("v"));
    let t = tidy(&mut d, &rows, "pie");
    assert_eq!(d.series[0].values, [Some(5.0), Some(0.0), Some(3.0)]);
    assert_eq!(t.below_zero, 1);
}

#[test]
fn a_pie_folds_its_tail_into_other() {
    let rows: Vec<Value> = (1..=30)
        .map(|i| rec(&format!("s{i}"), Value::Num(f64::from(i))))
        .collect();
    let mut d = chart_data(&rows, "k", &Value::str("v"));
    let t = tidy(&mut d, &rows, "donut");
    assert_eq!(d.labels.len(), MAX_SLICES + 1);
    assert_eq!(d.labels.last().map(String::as_str), Some(OTHER));
    let rest: f64 = (13..=30).map(f64::from).sum();
    assert_eq!(d.series[0].values.last(), Some(&Some(rest)));
    assert_eq!(t.folded, 18);
    assert_eq!(t.problem(), None, "folding is no problem");
    // Thirteen slices draw as they are.
    let mut d = chart_data(&rows[..13], "k", &Value::str("v"));
    tidy(&mut d, &rows[..13], "pie");
    assert_eq!(d.labels.len(), 13);
}

#[test]
fn a_pie_of_zeros_is_empty_and_bars_of_zeros_are_not() {
    let rows = vec![rec("a", Value::Num(0.0)), rec("b", Value::Num(0.0))];
    let d = chart_data(&rows, "k", &Value::str("v"));
    assert!(chart_is_empty(&d, "pie"));
    assert!(!chart_is_empty(&d, "bar"));
    assert!(chart_is_empty(
        &chart_data(&[], "k", &Value::str("v")),
        "bar"
    ));
}

#[test]
fn scatter_records_need_a_number_x_and_sizes_are_read() {
    let mk = |x: Value, s: Value| {
        Value::map(
            [
                ("x".to_string(), x),
                ("y".to_string(), Value::Num(1.0)),
                ("s".to_string(), s),
            ]
            .into_iter()
            .collect(),
        )
    };
    let rows = vec![
        mk(Value::Num(1.0), Value::Num(4.0)),
        mk(Value::str("x"), Value::Num(2.0)),
        mk(Value::Num(3.0), Value::Null),
    ];
    let mut d = chart_data(&rows, "x", &Value::str("y"));
    d.sizes = sizes_of(&rows, "s");
    let t = tidy(&mut d, &rows, "scatter");
    assert_eq!(t.skipped, 1);
    assert_eq!(d.xs, [Some(1.0), Some(3.0)]);
    assert_eq!(d.sizes, [Some(4.0), None]);
}

#[test]
fn the_nearest_value_agrees_with_a_scan() {
    assert_eq!(nearest(&[], 3.0), None);
    let xs: Vec<f64> = (0..500).map(|i| f64::from(i) * 1.5).collect();
    for k in -10..800 {
        let at = f64::from(k) * 0.97;
        let scan = (0..xs.len())
            .min_by(|a, b| {
                let (da, db) = ((xs[*a] - at).abs(), (xs[*b] - at).abs());
                da.partial_cmp(&db).unwrap().then(a.cmp(b))
            })
            .unwrap();
        assert_eq!(nearest(&xs, at), Some(scan), "at {at}");
    }
}

/// Given a radial or funnel chart of two series, when tidied, then only the first series is
/// read, so a record only the second series has a number for is left out, not drawn as zero.
#[test]
fn radial_and_funnel_read_their_first_series_before_keeping_records() {
    let row = |k: &str, a: Value, b: Value| {
        Value::map(
            [
                ("k".to_string(), Value::str(k)),
                ("a".to_string(), a),
                ("b".to_string(), b),
            ]
            .into_iter()
            .collect(),
        )
    };
    let rows = vec![
        row("p", Value::Num(3.0), Value::Num(1.0)),
        row("q", Value::Null, Value::Num(2.0)),
    ];
    let y = Value::list(vec![Value::str("a"), Value::str("b")]);
    for kind in ["radial", "funnel"] {
        let mut d = chart_data(&rows, "k", &y);
        let t = tidy(&mut d, &rows, kind);
        assert_eq!(d.series.len(), 1, "{kind}");
        assert_eq!(d.labels, ["p"], "{kind}");
        assert_eq!(t.skipped, 1, "{kind}");
    }
}
