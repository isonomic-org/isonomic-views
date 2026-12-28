// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless tests for the chart kinds beyond bars, lines and areas, and for what every chart
//! gives a reader without the pointer: bars across with axis titles, the keyboard walking
//! the points with each read out, nulls as gaps, thousands of points downsampled, radar,
//! radial, heat map and funnel charts at their edges, and the name, summary and data table
//! a chart gives assistive technology.

#[path = "layout_support/mod.rs"]
mod layout_support;

use layout_support::{Shown, run};
use std::rc::Rc;

use ui::{ElementId, Role};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::Limits;
use views_runtime::{FixtureHost, Frame, MemoryStore};

fn view(body: &str) -> String {
    format!(r#"<View version="0.1">{body}</View>"#)
}

const MONTHS: &str =
    r#"[{m: "Jan", a: 4, b: 1}, {m: "Feb", a: 7, b: null}, {m: "Mar", a: 2, b: 5}]"#;

/// The figure, data table and plot element IDs of chart `nth`.
fn ids(s: &mut Shown, nth: usize) -> (ElementId, ElementId, ElementId) {
    let id = s.node("Chart", nth);
    let pane = s.pane.clone();
    s.cx.update(|cx| {
        let p = pane.read(cx);
        let (fig, data) = p.chart_figure_ids(id, &Frame::root());
        (fig, data, p.chart_plot_ids(id, &Frame::root()).0)
    })
}

/// Given a bar chart across with axis titles, when drawn, then it is a figure named by its
/// label whose summary gives its kind and range, with a data table of a row per record.
fn a_chart_has_a_name_a_summary_and_a_table() {
    let mut s = Shown::open(
        &view(&format!(
            r#"<Chart type="bar" horizontal data={{{MONTHS}}} x="m" y="a" xTitle="Month" yTitle="Sales" label="Sales by month" />
               <Chart type="line" data={{{MONTHS}}} x="m" y={{["a", "b"]}} />"#
        )),
        720.,
        900.,
    );
    let (fig, data, _) = ids(&mut s, 0);
    let fig = s.snap(fig).expect("figure");
    assert_eq!(fig.role(), Some(Role::Figure));
    assert_eq!(fig.label(), Some("Sales by month"));
    assert_eq!(
        fig.description(),
        Some("Horizontal bar chart, 3 points. a: lowest 2 (Mar), highest 7 (Feb)")
    );
    let data = s.snap(data).expect("data table");
    assert_eq!(data.role(), Some(Role::Table));
    assert_eq!(data.label(), Some("Sales by month: data"));
    // With no label, the kind names it.
    let (fig, _, _) = ids(&mut s, 1);
    assert_eq!(s.snap(fig).expect("figure").label(), Some("Line chart"));
    assert_eq!(
        s.shown("Chart", 1).as_deref(),
        Some("3 points, 2 series: a, b")
    );
}

/// Given a line chart of two series, when the reader tabs to it and presses arrow keys, then
/// it walks from point to point, showing the box of values and reading each point out, a gap
/// as no value; Escape lets go.
fn the_keyboard_walks_the_points() {
    let mut s = Shown::open(
        &view(&format!(
            r#"<Chart type="line" data={{{MONTHS}}} x="m" y={{["a", "b"]}} />"#
        )),
        720.,
        900.,
    );
    let (_, _, plot) = ids(&mut s, 0);
    let id = s.node("Chart", 0);
    let pane = s.pane.clone();
    let tip =
        s.cx.update(|cx| pane.read(cx).chart_plot_ids(id, &Frame::root()).1);
    s.window(|w, cx| w.focus_next(cx));
    let label = |s: &mut Shown| {
        s.snap(plot.clone())
            .and_then(|e| e.label().map(str::to_string))
    };
    assert_eq!(
        label(&mut s).as_deref(),
        Some("Chart. Press an arrow key to read its points.")
    );
    assert!(s.snap(tip.clone()).is_none(), "no box before a point");
    assert_eq!(
        s.snap(plot.clone()).and_then(|e| e.focused()),
        Some(true),
        "the plot has the focus"
    );
    s.press("right");
    assert_eq!(label(&mut s).as_deref(), Some("Jan: a 4, b 1"));
    assert!(s.snap(tip.clone()).is_some(), "the box shows at the point");
    s.press("right");
    assert_eq!(label(&mut s).as_deref(), Some("Feb: a 7, b no value"));
    s.press("end");
    assert_eq!(label(&mut s).as_deref(), Some("Mar: a 2, b 5"));
    s.press("right");
    assert_eq!(
        label(&mut s).as_deref(),
        Some("Mar: a 2, b 5"),
        "stays on the last"
    );
    s.press("home");
    assert_eq!(label(&mut s).as_deref(), Some("Jan: a 4, b 1"));
    s.press("escape");
    assert!(s.snap(tip).is_none(), "Escape lets go");
}

/// Records `{x, y}` with `y` from `y(i)`, as host data.
fn records(n: usize, y: impl Fn(usize) -> f64) -> Value {
    Value::list(
        (0..n)
            .map(|i| {
                let m = [("x", (i % 997) as f64), ("y", y(i))]
                    .into_iter()
                    .map(|(k, v)| (k.to_string(), Value::Num(v)));
                Value::map(m.collect())
            })
            .collect(),
    )
}

/// Given a line of five thousand records and a scatter chart of three thousand from the
/// host, when drawn, then each draws a downsampled share and says how many it has of all;
/// the line's summary describes every record, its lowest and highest, and its data table
/// says how many records it holds of all.
fn thousands_of_points_are_downsampled() {
    let src = view(
        r#"<Chart type="line" data={data.line} x="x" y="y" />
           <Chart type="scatter" data={data.dots} x="x" y="y" />"#,
    );
    let host = FixtureHost::default()
        .with_data(
            "line",
            records(5_000, |i| match i {
                1_234 => -50.0,
                3_210 => 900.0,
                _ => (i % 13) as f64,
            }),
        )
        .with_data("dots", records(3_000, |i| ((i * 31) % 89) as f64));
    let host = Rc::new(host);
    let mut s = Shown::with(
        move || ViewPane::with_host(&src, host, MemoryStore::handle(), Limits::default()),
        720.,
        900.,
    );
    let shown = s.shown("Chart", 0).unwrap_or_default();
    assert!(shown.ends_with(" points of 5000"), "{shown}");
    let n: usize = shown.split(' ').next().unwrap_or("0").parse().unwrap_or(0);
    assert!((400..=520).contains(&n), "{shown}");
    let (fig, data, _) = ids(&mut s, 0);
    let summary = s
        .snap(fig)
        .and_then(|f| f.description().map(str::to_string));
    let summary = summary.unwrap_or_default();
    assert!(
        summary.starts_with(&format!("Line chart, 5000 points, {n} shown.")),
        "{summary}"
    );
    assert!(
        summary.contains("lowest -50 (237), highest 900 (219)"),
        "{summary}"
    );
    let data = s.snap(data).and_then(|d| d.label().map(str::to_string));
    assert_eq!(
        data.as_deref(),
        Some(format!("Line chart: data, {n} of 5000 records").as_str())
    );
    let shown = s.shown("Chart", 1).unwrap_or_default();
    assert!(shown.ends_with(" points of 3000"), "{shown}");
}

/// Given a scatter chart whose records are not in order of x, when the keyboard walks it,
/// then it goes from the lowest x to the highest.
fn a_scatter_chart_walks_by_x() {
    let mut s = Shown::open(
        &view(
            r#"<Chart type="scatter" data={[{x: 3, y: 1}, {x: 1, y: 2}, {x: 2, y: 3}]} x="x" y="y" />"#,
        ),
        720.,
        900.,
    );
    let (_, _, plot) = ids(&mut s, 0);
    s.window(|w, cx| w.focus_next(cx));
    let label = |s: &mut Shown| {
        s.snap(plot.clone())
            .and_then(|e| e.label().map(str::to_string))
    };
    s.press("right");
    assert_eq!(label(&mut s).as_deref(), Some("y x 1, y 2"));
    s.press("right");
    assert_eq!(label(&mut s).as_deref(), Some("y x 2, y 3"));
    s.press("right");
    assert_eq!(label(&mut s).as_deref(), Some("y x 3, y 1"));
}

/// Given a radar of two axes, a radial chart, a heat map with nulls and a funnel, when drawn,
/// then each draws its records without a warning, and says what it is.
fn radar_radial_heat_map_and_funnel_draw_at_their_edges() {
    let mut s = Shown::open(
        &view(&format!(
            r#"<Chart type="radar" data={{[{{k: "Speed", a: 3, b: 4}}, {{k: "Range", a: 5, b: 1}}]}} x="k" y={{["a", "b"]}} />
               <Chart type="radial" data={{{MONTHS}}} x="m" y="a" />
               <Chart type="heatmap" data={{{MONTHS}}} x="m" y={{["a", "b"]}} format="number" />
               <Chart type="funnel" data={{[{{s: "Visits", n: 1000}}, {{s: "Carts", n: 300}}, {{s: "Paid", n: 120}}]}} x="s" y="n" />
               <Chart type="heatmap" data={{[{{m: "Jan", a: null}}]}} x="m" y="a" />"#
        )),
        720.,
        1600.,
    );
    assert_eq!(
        s.shown("Chart", 0).as_deref(),
        Some("2 points, 2 series: a, b")
    );
    assert_eq!(s.shown("Chart", 1).as_deref(), Some("3 points"));
    assert_eq!(s.shown("Chart", 2).as_deref(), Some("3 points, 2 series"));
    assert_eq!(s.shown("Chart", 3).as_deref(), Some("3 points"));
    assert_eq!(s.shown("Chart", 4).as_deref(), Some("No data"), "only gaps");
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    for (nth, kind) in [
        (0, "Radar chart"),
        (1, "Radial chart"),
        (2, "Heat map"),
        (3, "Funnel chart"),
    ] {
        let (fig, _, _) = ids(&mut s, nth);
        let label = s.snap(fig).and_then(|f| f.label().map(str::to_string));
        assert_eq!(label.as_deref(), Some(kind));
    }
    // A heat map's rows walk by keyboard too: its plot is drawn.
    let (_, _, plot) = ids(&mut s, 2);
    assert!(s.snap(plot).is_some());
}

fn main() {
    run(
        "chart_kinds",
        &[
            (
                "a_chart_has_a_name_a_summary_and_a_table",
                a_chart_has_a_name_a_summary_and_a_table,
            ),
            (
                "the_keyboard_walks_the_points",
                the_keyboard_walks_the_points,
            ),
            (
                "thousands_of_points_are_downsampled",
                thousands_of_points_are_downsampled,
            ),
            ("a_scatter_chart_walks_by_x", a_scatter_chart_walks_by_x),
            (
                "radar_radial_heat_map_and_funnel_draw_at_their_edges",
                radar_radial_heat_map_and_funnel_draw_at_their_edges,
            ),
        ],
    );
}
