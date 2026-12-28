// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for `Stat`, `Progress`, `ProgressRing` and the sparkline: a sparkline
//! draws inside a stat, a null stat shows a dash, a null progress notes no number, a ring
//! clamps its value and draws what it holds, and a chart's formats and colors draw.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets, px, size, test::TestWindowExt,
};
use views_gpui::ViewPane;
use views_ir::Limits;
use views_runtime::{FixtureHost, MemoryStore};

const SRC: &str = r#"<View version="0.1" local={{ months: [
  {month: "2026-01", day: "2026-01-05", sales: 18300, cost: 9000},
  {month: "2026-02", day: "2026-02-05", sales: 21000, cost: "8200"},
  {month: "2026-03", day: "2026-03-05", sales: null, cost: 9900},
  {month: "2026-04", day: "2026-04-05", sales: 25400, cost: 10100}
], none: null }}>
  <Stat label="Revenue" value={currency(25400)} delta={0.12} deltaFormat="percent">
    <Chart type="sparkline" data={local.months} x="month" y="sales" />
  </Stat>
  <Stat label="Margin" value={local.none} delta={-3} />
  <Stat label="Visits" value={0} delta="Since May" deltaTone="info" />
  <Progress value={local.none} label="Upload" />
  <Progress value={150} label="Done" />
  <ProgressRing value={40} label="Done"><Text>40%</Text></ProgressRing>
  <ProgressRing value={150} size="sm" />
  <ProgressRing value={local.none} size="lg" tone="success" />
  <Chart type="bar" data={local.months} x="day" y="sales" format="compact" xFormat="date" colors={["chart-3"]} />
  <Chart type="line" data={local.months} x="month" y={["sales", "cost"]} format="currency" xFormat="date" colors={["green", "red"]} />
  <Chart type="pie" data={local.months} x="month" y="cost" colors={["blue", "green"]} legend />
  <Chart type="sparkline" data={local.months} x="month" y={["sales", "cost"]} height="xs" />
  <Chart type="sparkline" data={[]} x="month" y="sales" />
  <Chart type="sparkline" data={[{month: "a", sales: 4}, {month: "b", sales: 4}]} x="month" y="sales" />
</View>"#;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn of(src: &'static str) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let host = Rc::new(FixtureHost::default());
        let (h, pane) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(720.), px(2400.)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| {
                        cx.new(|_| {
                            ViewPane::with_host(src, host, MemoryStore::handle(), Limits::default())
                        })
                    },
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane };
        for _ in 0..4 {
            s.cx.update_window(s.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            s.cx.run_until_parked();
        }
        s
    }

    /// What the `nth` node with this tag noted ("" when nothing).
    fn shown(&mut self, tag: &str, nth: usize) -> String {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let p = pane.read(cx);
            let doc = p.runtime().doc();
            let id = doc
                .preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == tag)
                .nth(nth)
                .expect("node");
            p.shown(id).unwrap_or_default().to_string()
        })
    }

    fn codes(&mut self) -> Vec<String> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            (pane.read(cx).diagnostics().into_iter())
                .map(|d| format!("{}: {}", d.code, d.message))
                .collect()
        })
    }
}

/// The null sale is a gap in its place, not a record left out: no warning.
fn only_the_missing_sales_are_reported() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.codes(), Vec::<String>::new());
}

fn a_sparkline_draws_inside_a_stat() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown("Stat", 0), "$25,400.00");
    assert_eq!(s.shown("Chart", 0), "4 points", "the null sale is a gap");
}

fn a_null_stat_shows_a_dash() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown("Stat", 1), "\u{2013}");
    assert_eq!(s.shown("Stat", 2), "0");
}

fn a_null_progress_notes_no_number_and_others_clamp() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown("Progress", 0), "");
    assert_eq!(s.shown("Progress", 1), "100");
}

fn a_ring_clamps_and_draws_what_it_holds() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown("ProgressRing", 0), "40");
    assert_eq!(s.shown("ProgressRing", 1), "100");
    assert_eq!(s.shown("ProgressRing", 2), "0");
    assert_eq!(s.shown("Text", 0), "40%");
}

fn formats_and_colors_draw() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown("Chart", 1), "4 points");
    assert_eq!(s.shown("Chart", 2), "4 points, 2 series: sales, cost");
    assert_eq!(
        s.shown("Chart", 3),
        "4 points: 2026-01, 2026-02, 2026-03, 2026-04"
    );
}

fn sparklines_of_several_empty_and_flat_data_draw() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown("Chart", 4), "4 points, 2 series");
    assert_eq!(s.shown("Chart", 5), "No data");
    assert_eq!(s.shown("Chart", 6), "2 points");
}

const TESTS: &[(&str, fn())] = &[
    (
        "only_the_missing_sales_are_reported",
        only_the_missing_sales_are_reported,
    ),
    (
        "a_sparkline_draws_inside_a_stat",
        a_sparkline_draws_inside_a_stat,
    ),
    ("a_null_stat_shows_a_dash", a_null_stat_shows_a_dash),
    (
        "a_null_progress_notes_no_number_and_others_clamp",
        a_null_progress_notes_no_number_and_others_clamp,
    ),
    (
        "a_ring_clamps_and_draws_what_it_holds",
        a_ring_clamps_and_draws_what_it_holds,
    ),
    ("formats_and_colors_draw", formats_and_colors_draw),
    (
        "sparklines_of_several_empty_and_flat_data_draw",
        sparklines_of_several_empty_and_flat_data_draw,
    ),
];

/// Runs every test whose name contains the first non-flag argument, like the standard harness.
fn main() {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    let mut failed = Vec::new();
    let mut ran = 0;
    for (name, test) in TESTS {
        if filter.as_deref().is_some_and(|f| !name.contains(f)) {
            continue;
        }
        ran += 1;
        let ok = std::panic::catch_unwind(test).is_ok();
        println!("test {name} ... {}", if ok { "ok" } else { "FAILED" });
        if !ok {
            failed.push(*name);
        }
    }
    let verdict = if failed.is_empty() { "ok" } else { "FAILED" };
    println!(
        "\ntest result: {verdict}. {} passed; {} failed",
        ran - failed.len(),
        failed.len()
    );
    if !failed.is_empty() {
        std::process::exit(1);
    }
}
