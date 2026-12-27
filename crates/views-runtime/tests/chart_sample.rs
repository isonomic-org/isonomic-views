// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Charts of many records are thinned to what they can show apart, and a chart reads out in
//! words: a summary and a line per record.

use views_runtime::{
    MAX_DOTS, MAX_POINTS, NO_VALUE, Value, chart_data, chart_point, chart_summary, downsample,
};

fn rows(n: usize, y: impl Fn(usize) -> Value) -> Vec<Value> {
    (0..n)
        .map(|i| {
            Value::map(
                [
                    ("x".to_string(), Value::Num(i as f64)),
                    ("y".to_string(), y(i)),
                ]
                .into_iter()
                .collect(),
            )
        })
        .collect()
}

/// Given a line of ten thousand records with one spike and one gap, when it is downsampled,
/// then about the budget is kept, the first, the last and the spike among them, and the gap.
#[test]
fn a_long_line_keeps_its_shape_and_its_gaps() {
    let r = rows(10_000, |i| match i {
        4_321 => Value::Num(1_000.0),
        7_000 => Value::Null,
        _ => Value::Num((i % 7) as f64),
    });
    let mut d = chart_data(&r, "x", &Value::str("y"));
    let dropped = downsample(&mut d, "line");
    let n = d.labels.len();
    assert_eq!(dropped + n, 10_000);
    assert!((MAX_POINTS - 10..=MAX_POINTS + 10).contains(&n), "{n}");
    assert_eq!(d.labels.first().map(String::as_str), Some("0"));
    assert_eq!(d.labels.last().map(String::as_str), Some("9999"));
    assert!(d.labels.iter().any(|l| l == "4321"), "the spike stays");
    assert!(d.series[0].values.contains(&None), "the gap stays");
    // The same data picks the same records.
    let mut again = chart_data(&r, "x", &Value::str("y"));
    downsample(&mut again, "line");
    assert_eq!(again, d);
}

/// Given a chart of no more than the budget, or a pie, when downsampled, nothing is dropped.
#[test]
fn short_charts_and_pies_are_whole() {
    let r = rows(MAX_POINTS, |i| Value::Num(i as f64));
    let mut d = chart_data(&r, "x", &Value::str("y"));
    assert_eq!(downsample(&mut d, "bar"), 0);
    let r = rows(5_000, |i| Value::Num(i as f64));
    let mut d = chart_data(&r, "x", &Value::str("y"));
    assert_eq!(downsample(&mut d, "pie"), 0);
}

/// Given a scatter chart of twenty thousand dots, when thinned, then at most the budget is
/// kept and the extremes are drawn.
#[test]
fn a_dense_scatter_keeps_one_dot_per_cell() {
    let r = rows(20_000, |i| Value::Num(((i * 7919) % 1_000) as f64));
    let mut d = chart_data(&r, "x", &Value::str("y"));
    downsample(&mut d, "scatter");
    assert!(d.labels.len() <= MAX_DOTS, "{}", d.labels.len());
    assert!(d.labels.len() > MAX_DOTS / 4, "{}", d.labels.len());
    assert_eq!(d.labels.first().map(String::as_str), Some("0"));
}

#[test]
fn a_chart_reads_out_as_a_summary_and_a_line_per_point() {
    let r = vec![
        Value::map(
            [
                ("m".to_string(), Value::str("Jan")),
                ("a".to_string(), Value::Num(4.0)),
                ("b".to_string(), Value::Num(1.0)),
            ]
            .into_iter()
            .collect(),
        ),
        Value::map(
            [
                ("m".to_string(), Value::str("Feb")),
                ("a".to_string(), Value::Num(9.0)),
            ]
            .into_iter()
            .collect(),
        ),
    ];
    let y = Value::list(vec![Value::str("a"), Value::str("b")]);
    let d = chart_data(&r, "m", &y);
    assert_eq!(
        chart_summary(&d, "bar", true, None, None),
        "Horizontal bar chart, 2 points, 2 series. a: lowest 4 (Jan), highest 9 (Feb); \
         b: lowest 1 (Jan), highest 1 (Jan)"
    );
    assert_eq!(chart_point(&d, 0, false, None, None), "Jan: a 4, b 1");
    assert_eq!(
        chart_point(&d, 1, false, None, None),
        format!("Feb: a 9, b {NO_VALUE}")
    );
    let one = chart_data(&r, "m", &Value::str("a"));
    assert_eq!(
        chart_point(&one, 1, false, Some("currency"), None),
        "Feb: $9.00"
    );
}
