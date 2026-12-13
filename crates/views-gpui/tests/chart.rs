// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for `Chart`: several series get a legend that names them, and one
//! series none unless asked; `stacked` counts for bars and areas only; a pie or donut lists
//! its slices when asked; scatter, empty and broken data draw without a fault; a chart is
//! whole in its first frame, with no appear animation, even when motion is not reduced.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets, px, size, test::TestWindowExt,
};
use views_gpui::ViewPane;
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, Frame, MemoryStore};

const SRC: &str = r#"<View version="0.1" local={{ months: [
  {month: "Jan", web: 4, store: 3, app: 1},
  {month: "Feb", web: 5, store: "2", app: null},
  {month: "Mar", web: -1, store: 6, app: 2}
] }}>
  <Chart type="bar" data={local.months} x="month" y={["web", {key: "store", label: "Store", color: "green"}, "app"]} />
  <Chart type="bar" data={local.months} x="month" y="web" />
  <Chart type="area" data={local.months} x="month" y={["web", "store"]} stacked legend={false} />
  <Chart type="line" data={local.months} x="month" y={["web", "store"]} stacked />
  <Chart type="donut" data={local.months} x="month" y="web" legend />
  <Chart type="pie" data={local.months} x="month" y="web" />
  <Chart type="scatter" data={[{a: 1, b: 2}, {a: "x", b: 3}, {a: 4, b: null}]} x="a" y={["b"]} />
  <Chart type="bar" data={[]} x="month" y={["web", "store"]} />
  <Chart type="line" data={null} x="month" y={[null, {label: "no key"}]} />
  <Chart type="area" data={local.months} x="month" y="web" stacked />
</View>"#;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn of(src: &'static str) -> Self {
        let mut s = Self::open(src, true);
        s.settle();
        s
    }

    /// The view in a window, with reduced motion on or off, before its first frame.
    fn open(src: &'static str, reduce_motion: bool) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let host = Rc::new(FixtureHost::default());
        let (h, pane) = cx
            .update(|cx| {
                cx.set_reduce_motion(reduce_motion);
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
        Self { cx, h, pane }
    }

    fn frame(&mut self) {
        self.cx
            .update_window(self.h, |_, window, cx| window.render_frame(cx))
            .expect("frame");
    }

    fn settle(&mut self) {
        for _ in 0..4 {
            self.frame();
            self.cx.run_until_parked();
        }
    }

    /// A hash of the window's pixels: two windows drawn alike give the same number.
    fn picture(&mut self) -> u64 {
        let img = self.cx.capture_screenshot(self.h).expect("capture");
        img.pixels().fold(17u64, |h, p| {
            h.wrapping_mul(1_000_003)
                .wrapping_add(u64::from(u32::from_le_bytes(p.0)))
        })
    }

    fn node(&mut self, nth: usize) -> NodeId {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let doc = pane.read(cx).runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == "Chart")
                .nth(nth)
                .expect("chart")
        })
    }

    fn shown(&mut self, nth: usize) -> String {
        let (pane, id) = (self.pane.clone(), self.node(nth));
        self.cx
            .update(|cx| pane.read(cx).shown(id).unwrap_or_default().to_string())
    }

    /// How many legend entries the chart draws.
    fn keys(&mut self, nth: usize) -> usize {
        let (pane, id) = (self.pane.clone(), self.node(nth));
        let ids: Vec<_> = self.cx.update(|cx| {
            (0..8)
                .map(|i| pane.read(cx).chart_key_id(id, &Frame::root(), i))
                .collect()
        });
        self.cx
            .update_window(self.h, |_, window, _| {
                ids.into_iter()
                    .take_while(|i| window.try_find(i.clone()).is_some())
                    .count()
            })
            .expect("window")
    }
}

fn several_series_get_a_legend_that_names_them() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown(0), "3 points, 3 series: web, Store, app");
    assert_eq!(s.keys(0), 3);
}

fn one_series_has_no_legend() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown(1), "3 points");
    assert_eq!(s.keys(1), 0);
}

fn stacked_counts_for_bars_and_areas_and_the_legend_can_be_off() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown(2), "3 points, 2 series, stacked");
    assert_eq!(s.keys(2), 0, "legend={{false}}");
    assert_eq!(
        s.shown(3),
        "3 points, 2 series: web, store",
        "a line does not stack"
    );
    // One stacked series draws on the canvas, with nothing to stack it on.
    assert_eq!(s.shown(9), "3 points, stacked");
}

fn a_pie_lists_its_slices_when_asked() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown(4), "3 points: Jan, Feb, Mar");
    assert_eq!(s.keys(4), 3);
    assert_eq!(s.shown(5), "3 points");
    assert_eq!(s.keys(5), 0);
}

fn scatter_empty_and_broken_data_draw() {
    let mut s = Shown::of(SRC);
    // A record whose x or y is no number is left out of a scatter chart.
    assert_eq!(s.shown(6), "1 points");
    assert_eq!(s.shown(7), "No data");
    assert_eq!(s.keys(7), 0, "nothing to name");
    assert_eq!(s.shown(8), "No data", "entries without a key are no series");
}

/// Given each chart the library draws (bars, a line, an area, a pie, a donut) with motion
/// not reduced, when its first frame is drawn, then it is the same picture as with reduced
/// motion, where nothing ever animates: the data does not draw in, it is whole at once.
fn a_chart_is_whole_in_its_first_frame() {
    for chart in [
        r#"<Chart type="bar" data={local.months} x="month" y="web" />"#,
        r#"<Chart type="line" data={local.months} x="month" y="web" />"#,
        r#"<Chart type="area" data={local.months} x="month" y="web" />"#,
        r#"<Chart type="pie" data={local.months} x="month" y="web" />"#,
        r#"<Chart type="donut" data={local.months} x="month" y="web" />"#,
    ] {
        let src: &'static str = format!(
            r#"<View version="0.1" local={{{{ months: [{{month: "Jan", web: 4}}, {{month: "Feb", web: 7}}, {{month: "Mar", web: 2}}] }}}}>{chart}</View>"#
        )
        .leak();
        let (mut moving, mut still) = (Shown::open(src, false), Shown::open(src, true));
        moving.frame();
        still.frame();
        assert_eq!(moving.picture(), still.picture(), "{chart}");
    }
}

/// Given the same charts with motion not reduced, when each first frame is drawn, then no
/// chart asks for a next frame: nothing is left to draw in.
fn a_chart_asks_for_no_frame_to_appear() {
    for kind in ["bar", "line", "area", "pie", "donut"] {
        let src: &'static str = format!(
            r#"<View version="0.1" local={{{{ months: [{{month: "Jan", web: 4}}, {{month: "Feb", web: 7}}] }}}}><Chart type="{kind}" data={{local.months}} x="month" y="web" /></View>"#
        )
        .leak();
        let mut s = Shown::open(src, false);
        for _ in 0..2 {
            s.frame();
            let asked =
                s.cx.update_window(s.h, |_, window, cx| window.simulate_next_frame(cx))
                    .expect("window");
            assert_eq!(asked, 0, "{kind}");
        }
    }
}

const TESTS: &[(&str, fn())] = &[
    (
        "several_series_get_a_legend_that_names_them",
        several_series_get_a_legend_that_names_them,
    ),
    ("one_series_has_no_legend", one_series_has_no_legend),
    (
        "stacked_counts_for_bars_and_areas_and_the_legend_can_be_off",
        stacked_counts_for_bars_and_areas_and_the_legend_can_be_off,
    ),
    (
        "a_pie_lists_its_slices_when_asked",
        a_pie_lists_its_slices_when_asked,
    ),
    (
        "scatter_empty_and_broken_data_draw",
        scatter_empty_and_broken_data_draw,
    ),
    (
        "a_chart_asks_for_no_frame_to_appear",
        a_chart_asks_for_no_frame_to_appear,
    ),
    (
        "a_chart_is_whole_in_its_first_frame",
        a_chart_is_whole_in_its_first_frame,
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
