// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Charts of many records are thinned to what they can show apart, and a chart reads out in
//! words: a summary and a line per record.

use views_expr::Locale;
use views_runtime::{
    MAX_DOTS, MAX_POINTS, MAX_SPOKES, MAX_STAGES, MIN_SERIES_POINTS, NO_VALUE, Value, chart_cap,
    chart_data, chart_point, chart_summary, cut, downsample, order_by_x, share_of,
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
    let dropped = downsample(&mut d, "line", false);
    let n = d.labels.len();
    assert_eq!(dropped + n, 10_000);
    assert!((MAX_POINTS - 10..=MAX_POINTS + 10).contains(&n), "{n}");
    assert_eq!(d.labels.first().map(String::as_str), Some("0"));
    assert_eq!(d.labels.last().map(String::as_str), Some("9999"));
    assert!(d.labels.iter().any(|l| l == "4321"), "the spike stays");
    assert!(d.series[0].values.contains(&None), "the gap stays");
    // The same data picks the same records.
    let mut again = chart_data(&r, "x", &Value::str("y"));
    downsample(&mut again, "line", false);
    assert_eq!(again, d);
}

/// Given a chart of no more than the budget, or a pie, when downsampled, nothing is dropped.
#[test]
fn short_charts_and_pies_are_whole() {
    let r = rows(MAX_POINTS, |i| Value::Num(i as f64));
    let mut d = chart_data(&r, "x", &Value::str("y"));
    assert_eq!(downsample(&mut d, "line", false), 0);
    let r = rows(5_000, |i| Value::Num(i as f64));
    let mut d = chart_data(&r, "x", &Value::str("y"));
    assert_eq!(downsample(&mut d, "pie", false), 0);
    assert_eq!(
        downsample(&mut d, "bar", false),
        0,
        "bars are never sampled"
    );
    assert_eq!(downsample(&mut d, "heatmap", false), 0, "nor heat map rows");
}

/// Given a scatter chart of twenty thousand dots, when thinned, then at most the budget is
/// kept and the extremes are drawn.
#[test]
fn a_dense_scatter_keeps_one_dot_per_cell() {
    let r = rows(20_000, |i| Value::Num(((i * 7919) % 1_000) as f64));
    let mut d = chart_data(&r, "x", &Value::str("y"));
    downsample(&mut d, "scatter", false);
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
    let en = Locale::english();
    assert_eq!(
        chart_summary(&d, "bar", true, 2, None, None, &en),
        "Horizontal bar chart, 2 points, 2 series. a: lowest 4 (Jan), highest 9 (Feb); \
         b: lowest 1 (Jan), highest 1 (Jan)"
    );
    assert_eq!(chart_point(&d, 0, false, None, None, &en), "Jan: a 4, b 1");
    assert_eq!(
        chart_point(&d, 1, false, None, None, &en),
        format!("Feb: a 9, b {NO_VALUE}")
    );
    let one = chart_data(&r, "m", &Value::str("a"));
    assert_eq!(
        chart_point(&one, 1, false, Some("currency"), None, &en),
        "Feb: $9.00"
    );
    // Read in German, the same value takes the reader's marks.
    let de = chart_point(&one, 1, false, Some("currency"), None, &Locale::of("de-DE"));
    assert!(de.starts_with("Feb: ") && de.contains("9,00"), "{de}");
}

fn two(n: usize, a: impl Fn(usize) -> Value, b: impl Fn(usize) -> Value) -> Vec<Value> {
    (0..n)
        .map(|i| {
            Value::map(
                [
                    ("x".to_string(), Value::Num(i as f64)),
                    ("a".to_string(), a(i)),
                    ("b".to_string(), b(i)),
                ]
                .into_iter()
                .collect(),
            )
        })
        .collect()
}

/// Given two series whose peak and dip fall on the same record, so their total is flat, and
/// a null in one series alone, when the lines are downsampled, then both extremes and that
/// series' gap stay; stacked, the totals are thinned instead.
#[test]
fn each_series_keeps_its_own_extremes_and_gaps() {
    let r = two(
        10_000,
        |i| match i {
            6_001 => Value::Num(100.0),
            8_000 => Value::Null,
            _ => Value::Num(50.0),
        },
        |i| Value::Num(if i == 6_001 { 0.0 } else { 50.0 }),
    );
    let y = Value::list(vec![Value::str("a"), Value::str("b")]);
    let mut d = chart_data(&r, "x", &y);
    downsample(&mut d, "line", false);
    let n = d.labels.len();
    assert!(n <= MAX_POINTS + 20, "{n}");
    assert!(n >= 2 * MIN_SERIES_POINTS, "{n}");
    assert!(
        d.labels.iter().any(|l| l == "6001"),
        "the peak and the dip stay"
    );
    assert!(d.series[0].values.contains(&None), "a's own gap stays");
    assert!(!d.series[1].values.contains(&None), "b has no gap");
    let mut stacked = chart_data(&r, "x", &y);
    downsample(&mut stacked, "area", true);
    assert!(stacked.labels.len() <= MAX_POINTS + 20);
}

/// Given a line that flaps (a lone null, a spike just after) and then has a long outage,
/// when downsampled, then the outage keeps a null in every bucket it covers and no two
/// values kept on either side of a null are joined, for one series and for several.
#[test]
fn a_long_outage_after_a_flap_still_breaks_the_line() {
    let y = |i: usize| match i {
        2_010 => Value::Null,
        2_013 => Value::Num(50.0),
        2_016..=5_015 => Value::Null,
        _ => Value::Num((i % 5) as f64),
    };
    let one = rows(10_000, y);
    let several = two(10_000, y, |i| Value::Num((i % 3) as f64));
    for (r, key) in [
        (&one, Value::str("y")),
        (
            &several,
            Value::list(vec![Value::str("a"), Value::str("b")]),
        ),
    ] {
        let mut d = chart_data(r, "x", &key);
        downsample(&mut d, "line", false);
        let at: Vec<usize> = d.labels.iter().map(|l| l.parse().unwrap()).collect();
        let first = &d.series[0].values;
        let nulls = (at.iter().zip(first))
            .filter(|(i, v)| (2_016..=5_015).contains(*i) && v.is_none())
            .count();
        assert!(nulls > 1, "the outage keeps a null per bucket: {nulls}");
        // Between two values drawn next to each other, the record had no null.
        let shown: Vec<usize> = (at.iter().zip(first))
            .filter(|(_, v)| v.is_some())
            .map(|(i, _)| *i)
            .collect();
        let kept_null = |a: usize, b: usize| {
            (at.iter().zip(first)).any(|(i, v)| v.is_none() && (a..b).contains(i))
        };
        for w in shown.windows(2) {
            let gap = (w[0]..w[1]).any(|i| matches!(y(i), Value::Null));
            assert!(
                !gap || kept_null(w[0], w[1]),
                "{} to {} bridges a gap",
                w[0],
                w[1]
            );
        }
    }
}

/// Given a sparkline of many records with a gap, when downsampled, then it keeps its gap.
#[test]
fn a_long_sparkline_is_thinned_and_keeps_its_gap() {
    let r = rows(5_000, |i| {
        if i == 2_500 {
            Value::Null
        } else {
            Value::Num(i as f64)
        }
    });
    let mut d = chart_data(&r, "x", &Value::str("y"));
    assert!(downsample(&mut d, "sparkline", false) > 0);
    assert!(d.series[0].values.contains(&None));
}

/// Given more categories than a kind draws, when cut, then the first are kept in order and
/// the rest counted: bars and heat map rows at the point budget, radar spokes and radial
/// rings at theirs, funnel stages at theirs; a line or a pie is never cut.
#[test]
fn categories_are_cut_to_their_first() {
    for (kind, cap) in [
        ("bar", MAX_POINTS),
        ("heatmap", MAX_POINTS),
        ("radar", MAX_SPOKES),
        ("radial", MAX_SPOKES),
        ("funnel", MAX_STAGES),
    ] {
        assert_eq!(chart_cap(kind), Some(cap));
        let r = rows(cap + 7, |i| Value::Num(i as f64));
        let mut d = chart_data(&r, "x", &Value::str("y"));
        assert_eq!(cut(&mut d, kind), 7, "{kind}");
        assert_eq!(d.labels.len(), cap);
        assert_eq!(d.labels.last().cloned(), Some((cap - 1).to_string()));
    }
    let r = rows(MAX_POINTS + 7, |i| Value::Num(i as f64));
    for kind in ["line", "pie", "scatter"] {
        let mut d = chart_data(&r, "x", &Value::str("y"));
        assert_eq!(cut(&mut d, kind), 0, "{kind}");
    }
}

/// Given a scatter chart of several series, when thinned, then all of them together keep
/// no more than the dot budget.
#[test]
fn a_scatter_of_several_series_keeps_the_dot_budget() {
    let r = two(
        20_000,
        |i| Value::Num(((i * 7919) % 1_000) as f64),
        |i| Value::Num(((i * 104_729) % 997) as f64),
    );
    let y = Value::list(vec![Value::str("a"), Value::str("b")]);
    let mut d = chart_data(&r, "x", &y);
    downsample(&mut d, "scatter", false);
    let dots: usize = (d.series.iter())
        .map(|s| s.values.iter().flatten().count())
        .sum();
    assert!(dots <= MAX_DOTS, "{dots}");
}

/// Given a thinned chart, its summary says how many of its points are shown; a scatter
/// record with no value shown reads its x and no value.
#[test]
fn the_summary_tells_what_is_shown_and_a_bare_dot_reads() {
    let r = rows(3, |i| Value::Num(i as f64));
    let d = chart_data(&r, "x", &Value::str("y"));
    let en = Locale::english();
    let s = chart_summary(&d, "line", false, 2, None, None, &en);
    assert!(s.starts_with("Line chart, 3 points, 2 shown."), "{s}");
    let r = rows(1, |_| Value::Null);
    let d = chart_data(&r, "x", &Value::str("y"));
    assert_eq!(
        chart_point(&d, 0, true, None, None, &en),
        format!("x 0: {NO_VALUE}")
    );
}

/// Given scatter records out of order, when ordered, then they run by x, every list with
/// them, a record without x last.
#[test]
fn scatter_records_order_by_x() {
    let r: Vec<Value> = [3.0, 1.0, 2.0]
        .iter()
        .map(|x| {
            Value::map(
                [
                    ("x".to_string(), Value::Num(*x)),
                    ("y".to_string(), Value::Num(x * 10.0)),
                ]
                .into_iter()
                .collect(),
            )
        })
        .chain([Value::map(
            [("x".to_string(), Value::str("none"))]
                .into_iter()
                .collect(),
        )])
        .collect();
    let mut d = chart_data(&r, "x", &Value::str("y"));
    d.labels.swap(0, 3);
    d.xs.swap(0, 3);
    d.series[0].values.swap(0, 3);
    order_by_x(&mut d);
    assert_eq!(d.xs, vec![Some(1.0), Some(2.0), Some(3.0), None]);
    assert_eq!(
        d.series[0].values,
        vec![Some(10.0), Some(20.0), Some(30.0), None]
    );
}

#[test]
fn a_share_of_a_flat_range_is_none() {
    assert_eq!(share_of(5.0, 0.0, 10.0), Some(0.5));
    assert_eq!(share_of(f64::MAX, -f64::MAX, f64::MAX), Some(1.0));
    assert_eq!(share_of(1.0, 1.0, 1.0), None);
}
