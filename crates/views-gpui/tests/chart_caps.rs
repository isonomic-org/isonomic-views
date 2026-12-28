// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Charts past what they draw: categories are cut to their first with a line under the
//! chart that says so, a pie's folded tail is said too, the host's cap on the records a
//! chart reads is kept and told, and a sparkline breaks at a gap.

mod cell_support;

mod runner;

use cell_support::{Shown, view};
use views_ir::Limits;
use views_runtime::{MemoryStore, Value};

/// `n` records `{k, v}` in shared state, as `shared.items`.
fn open(body: &str, n: usize, limits: Limits) -> Shown {
    open_with(body, n, limits, |i| Value::Num((i + 1) as f64))
}

/// `n` records `{k, v}` with `v(i)` as their values, in shared state as `shared.items`.
fn open_with(body: &str, n: usize, limits: Limits, v: impl Fn(usize) -> Value) -> Shown {
    let store = MemoryStore::handle();
    let rows = (0..n)
        .map(|i| {
            let m = [
                ("k".to_string(), Value::str(format!("r{i}"))),
                ("v".to_string(), v(i)),
            ];
            Value::map(m.into_iter().collect())
        })
        .collect();
    store
        .borrow_mut()
        .set(&["items".to_string()], Value::list(rows));
    Shown::stored(&view("", body), 720., 1600., limits, store)
}

/// Given bars, a funnel and a radar past their caps, when drawn, then each draws its first
/// records, says how many of all under the chart, and warns of nothing.
fn categories_past_their_cap_draw_their_first_and_say_so() {
    let mut s = open(
        r#"<Chart type="bar" data={shared.items} x="k" y="v" />"#,
        507,
        Limits::default(),
    );
    assert!(
        s.text().contains("Showing the first 500 of 507."),
        "{}",
        s.text()
    );
    assert_eq!(s.note("Chart").as_deref(), Some("500 points of 507"));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let mut s = open(
        r#"<Chart type="funnel" data={shared.items} x="k" y="v" />"#,
        57,
        Limits::default(),
    );
    assert!(
        s.text().contains("Showing the first 50 of 57."),
        "{}",
        s.text()
    );
    let mut s = open(
        r#"<Chart type="radar" data={shared.items} x="k" y="v" />"#,
        30,
        Limits::default(),
    );
    assert!(
        s.text().contains("Showing the first 24 of 30."),
        "{}",
        s.text()
    );
    let mut s = open(
        r#"<Chart type="line" data={shared.items} x="k" y="v" />"#,
        600,
        Limits::default(),
    );
    assert!(
        !s.text().contains("Showing the first"),
        "a line is sampled, not cut"
    );
}

/// Given a pie of twenty slices, when drawn, then the line under it says how many folded.
fn a_folded_pie_says_so() {
    let mut s = open(
        r#"<Chart type="pie" data={shared.items} x="k" y="v" />"#,
        20,
        Limits::default(),
    );
    assert!(
        s.text()
            .contains("The last 8 slices are folded into \"Other\"."),
        "{}",
        s.text()
    );
    assert_eq!(s.note("Chart").as_deref(), Some("13 points of 20"));
    // The "Other" slice draws the folded records: none is said to be not drawn.
    assert!(!s.text().contains("not drawn"), "{}", s.text());
}

/// Given a funnel past its cap with records left out, when drawn, then the line under it
/// counts every record given and does not call what it draws the first.
fn a_cut_chart_with_records_left_out_counts_them() {
    let body = r#"<Chart type="funnel" data={shared.items} x="k" y="v" />"#;
    let mut s = open_with(body, 60, Limits::default(), |i| {
        if i % 12 == 3 {
            Value::str("n/a")
        } else {
            Value::Num((60 - i) as f64)
        }
    });
    assert!(s.text().contains("Showing 50 of 60."), "{}", s.text());
    assert_eq!(s.note("Chart").as_deref(), Some("50 points of 60"));
}

/// Given bars whose first 500 records are gaps and whose later ones have numbers, when
/// drawn, then the chart is not "No data": it draws the first 500 and says so.
fn a_cut_chart_of_leading_gaps_is_not_empty() {
    let body = r#"<Chart type="bar" data={shared.items} x="k" y="v" />"#;
    let mut s = open_with(body, 520, Limits::default(), |i| {
        if i < 500 {
            Value::Null
        } else {
            Value::Num(1.0)
        }
    });
    assert!(
        s.text().contains("Showing the first 500 of 520."),
        "{}",
        s.text()
    );
    assert_eq!(s.note("Chart").as_deref(), Some("500 points of 520"));
}

/// Given a host that lets a chart read 100 records, when a line and bars get 150, then each
/// reads 100, counts all 150 and warns of the 50 not read; the bars say so under them.
fn the_host_cap_on_chart_records_is_kept_and_told() {
    let limits = Limits::default().with_max_chart_records(100);
    let mut s = open(
        r#"<Chart type="line" data={shared.items} x="k" y="v" />"#,
        150,
        limits,
    );
    assert_eq!(s.note("Chart").as_deref(), Some("100 points of 150"));
    let warned = s.diagnostics().into_iter().any(|(code, message, _)| {
        code == "bad-value" && message.contains("50 records past the first 100 not read")
    });
    assert!(warned, "{:?}", s.diagnostics());
    let mut s = open(
        r#"<Chart type="bar" data={shared.items} x="k" y="v" />"#,
        150,
        limits,
    );
    assert!(
        s.text().contains("Showing the first 100 of 150."),
        "{}",
        s.text()
    );
}

/// Given a sparkline with a gap between two equal values, when drawn, then it is not the
/// line it would be without the gap: the gap breaks it.
fn a_sparkline_breaks_at_a_gap() {
    let spark = |v: &str| {
        let body = format!(
            r#"<Chart type="sparkline" data={{[{{v: 1}}, {{v: {v}}}, {{v: 1}}]}} x="k" y="v" />"#
        );
        Shown::sized(&view("", &body), 320., 200.)
    };
    let (mut gap, mut whole) = (spark("null"), spark("1"));
    assert_ne!(gap.picture(), whole.picture());
}

fn main() {
    runner::run(
        file!(),
        &[
            (
                "categories_past_their_cap_draw_their_first_and_say_so",
                categories_past_their_cap_draw_their_first_and_say_so,
            ),
            ("a_folded_pie_says_so", a_folded_pie_says_so),
            (
                "the_host_cap_on_chart_records_is_kept_and_told",
                the_host_cap_on_chart_records_is_kept_and_told,
            ),
            (
                "a_cut_chart_with_records_left_out_counts_them",
                a_cut_chart_with_records_left_out_counts_them,
            ),
            (
                "a_cut_chart_of_leading_gaps_is_not_empty",
                a_cut_chart_of_leading_gaps_is_not_empty,
            ),
            ("a_sparkline_breaks_at_a_gap", a_sparkline_breaks_at_a_gap),
        ],
    );
}
