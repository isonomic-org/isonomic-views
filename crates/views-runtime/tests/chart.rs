// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The numbers behind a chart: series from `y`, stacked spans, and round ticks.

use views_runtime::{Value, chart_data, extent, series_of, span_extent, spans, tick_text, ticks};

fn rec(pairs: &[(&str, Value)]) -> Value {
    Value::map(
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(),
    )
}

fn rows() -> Vec<Value> {
    vec![
        rec(&[
            ("month", Value::str("Jan")),
            ("web", Value::Num(3.0)),
            ("shop", Value::Num(2.0)),
        ]),
        rec(&[
            ("month", Value::str("Feb")),
            ("web", Value::Num(-1.0)),
            ("shop", Value::str("4")),
        ]),
        rec(&[("month", Value::str("Mar")), ("web", Value::str("n/a"))]),
    ]
}

#[test]
fn y_names_one_field_or_several_with_labels_and_colors() {
    assert_eq!(
        series_of(&Value::str("web")),
        vec![("web".into(), "web".into(), None)]
    );
    let y = Value::list(vec![
        Value::str("web"),
        rec(&[
            ("key", Value::str("shop")),
            ("label", Value::str("Shop")),
            ("color", Value::str("green")),
        ]),
        rec(&[("label", Value::str("No key"))]),
        Value::Null,
    ]);
    assert_eq!(
        series_of(&y),
        vec![
            ("web".into(), "web".into(), None),
            ("shop".into(), "Shop".into(), Some("green".into())),
        ]
    );
    assert!(series_of(&Value::Null).is_empty());
}

#[test]
fn each_series_reads_a_number_per_record() {
    let d = chart_data(
        &rows(),
        "month",
        &Value::list(vec![Value::str("web"), Value::str("shop")]),
    );
    assert_eq!(d.labels, vec!["Jan", "Feb", "Mar"]);
    assert_eq!(d.xs, vec![None, None, None], "months are no numbers");
    assert_eq!(d.series[0].values, vec![Some(3.0), Some(-1.0), None]);
    assert_eq!(
        d.series[1].values,
        vec![Some(2.0), Some(4.0), None],
        "numeric text counts"
    );
}

#[test]
fn stacked_spans_sit_on_the_series_before_on_their_own_side_of_zero() {
    let d = chart_data(
        &rows(),
        "month",
        &Value::list(vec![Value::str("web"), Value::str("shop")]),
    );
    let flat = spans(&d.series, false);
    assert_eq!(flat[1], vec![(0.0, 2.0), (0.0, 4.0), (0.0, 0.0)]);
    let s = spans(&d.series, true);
    assert_eq!(s[0], vec![(0.0, 3.0), (0.0, -1.0), (0.0, 0.0)]);
    // Feb: web is below zero, so shop starts at zero again.
    assert_eq!(s[1], vec![(3.0, 5.0), (0.0, 4.0), (0.0, 0.0)]);
    assert_eq!(span_extent(&s), (-1.0, 5.0));
    assert_eq!(span_extent(&[]), (0.0, 0.0));
}

#[test]
fn extent_skips_what_is_not_finite() {
    assert_eq!(extent([3.0, f64::NAN, -2.0, 8.0]), Some((-2.0, 8.0)));
    assert_eq!(extent([]), None);
}

#[test]
fn ticks_are_round_and_cover_the_range() {
    assert_eq!(ticks(0.0, 9.0, 4), vec![0.0, 5.0, 10.0]);
    assert_eq!(ticks(0.0, 100.0, 4), vec![0.0, 50.0, 100.0]);
    assert_eq!(ticks(-1.0, 5.0, 4), vec![-2.0, 0.0, 2.0, 4.0, 6.0]);
    assert_eq!(ticks(0.0, 0.3, 3), vec![0.0, 0.1, 0.2, 0.3]);
    // Flat, empty and broken ranges still have a step.
    assert_eq!(ticks(0.0, 0.0, 4), vec![0.0, 0.5, 1.0]);
    assert!(ticks(7.0, 7.0, 4).len() >= 2);
    assert_eq!(ticks(f64::NAN, 1.0, 4), ticks(0.0, 1.0, 4));
    assert_eq!(ticks(5.0, 0.0, 4), ticks(0.0, 5.0, 4));
    assert!(ticks(0.0, 1e300, 4).len() <= 101);
}

#[test]
fn ticks_stay_finite_when_the_range_overflows() {
    for (lo, hi) in [
        (-1e308, 1e308),
        (f64::MIN, f64::MAX),
        (f64::MAX, f64::MAX),
        (f64::MIN, f64::MIN),
        (-f64::MAX, 0.0),
    ] {
        let t = ticks(lo, hi, 4);
        assert!(t.len() >= 2, "{lo} {hi}: {t:?}");
        assert!(t.iter().all(|v| v.is_finite()), "{lo} {hi}: {t:?}");
        assert!(t.windows(2).all(|w| w[0] <= w[1]), "{lo} {hi}: {t:?}");
        assert!(t[0] <= lo && *t.last().unwrap() >= hi, "{lo} {hi}: {t:?}");
    }
}

#[test]
fn ticks_of_negative_and_tiny_ranges() {
    assert_eq!(
        ticks(-9.0, -1.0, 4),
        vec![-10.0, -8.0, -6.0, -4.0, -2.0, 0.0]
    );
    let t = ticks(-9.0, -1.0, 4);
    assert!(t.iter().all(|v| *v <= 0.0));
    let t = ticks(0.001, 0.004, 3);
    assert_eq!(t, vec![0.001, 0.002, 0.003, 0.004]);
    let text: Vec<_> = t.iter().map(|v| tick_text(*v, &t)).collect();
    assert_eq!(text, vec!["0.001", "0.002", "0.003", "0.004"]);
    let t = ticks(-0.004, -0.001, 3);
    let text: Vec<_> = t.iter().map(|v| tick_text(*v, &t)).collect();
    assert_eq!(text, vec!["-0.004", "-0.003", "-0.002", "-0.001"]);
    let t = ticks(-0.002, 0.002, 4);
    assert!(t.iter().any(|v| tick_text(*v, &t) == "0.000"), "{t:?}");
    assert!(t.iter().all(|v| tick_text(*v, &t) != "-0.000"), "{t:?}");
}

#[test]
fn tick_text_shows_the_digits_its_step_needs() {
    let t = ticks(0.0, 0.3, 3);
    let text: Vec<_> = t.iter().map(|v| tick_text(*v, &t)).collect();
    assert_eq!(text, vec!["0.0", "0.1", "0.2", "0.3"]);
    let t = ticks(-10.0, 10.0, 4);
    assert_eq!(tick_text(-10.0, &t), "-10");
    assert_eq!(tick_text(-0.0, &t), "0");
    assert_eq!(tick_text(2.0, &[2.0]), "2");
}
