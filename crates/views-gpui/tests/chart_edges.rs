// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for charts at their edges and what a reader does with them: records
//! without a number are left out with one warning, a pie below zero or of many slices, a
//! chart with nothing to draw says so, a scatter chart's dot sizes, a legend press hides a
//! series, the pointer over a canvas chart shows its values; and tone and palette words from
//! expressions outside their lists, and unknown progress values.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, Modifiers, MouseMoveEvent,
    PlatformInput, Point, WindowBounds, WindowOptions, assets::AllAssets, point, px, size,
    test::TestWindowExt,
};
use views_gpui::ViewPane;
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, Frame, MemoryStore};

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn of(body: &str) -> Self {
        let src = format!(r#"<View version="0.1" local={{{{ n: 1 }}}}>{body}</View>"#);
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let host = Rc::new(FixtureHost::default());
        let (h, pane) = cx
            .update(|cx| {
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(720.), px(1600.)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| {
                        cx.new(|_| {
                            ViewPane::with_host(
                                &src,
                                host,
                                MemoryStore::handle(),
                                Limits::default(),
                            )
                        })
                    },
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane };
        s.settle();
        s
    }

    fn settle(&mut self) {
        for _ in 0..3 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    fn node(&mut self, tag: &str, nth: usize) -> NodeId {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let doc = pane.read(cx).runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == tag)
                .nth(nth)
                .expect("node")
        })
    }

    fn shown(&mut self, tag: &str, nth: usize) -> String {
        let (pane, id) = (self.pane.clone(), self.node(tag, nth));
        self.cx
            .update(|cx| pane.read(cx).shown(id).unwrap_or_default().to_string())
    }

    /// The `bad-value` warnings, as their messages.
    fn warnings(&mut self) -> Vec<String> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            (pane.read(cx).diagnostics().into_iter())
                .filter(|d| d.code == "bad-value")
                .map(|d| d.message)
                .collect()
        })
    }

    fn found(&mut self, id: ui::ElementId) -> Option<Bounds<ui::Pixels>> {
        self.cx
            .update_window(self.h, |_, window, _| {
                window.try_find(id).map(|e| e.bounds())
            })
            .expect("window")
    }

    fn press_key(&mut self, chart: usize, i: usize) {
        let (pane, id) = (self.pane.clone(), self.node("Chart", chart));
        let key = self
            .cx
            .update(|cx| pane.read(cx).chart_key_id(id, &Frame::root(), i));
        self.cx
            .update_window(self.h, |_, window, cx| window.click(key, cx))
            .expect("window");
        self.settle();
    }

    fn plot_ids(&mut self, chart: usize) -> (ui::ElementId, ui::ElementId) {
        let (pane, id) = (self.pane.clone(), self.node("Chart", chart));
        self.cx
            .update(|cx| pane.read(cx).chart_plot_ids(id, &Frame::root()))
    }

    fn move_to(&mut self, position: Point<ui::Pixels>) {
        self.cx
            .update_window(self.h, |_, window, cx| {
                window.dispatch_event(
                    PlatformInput::MouseMove(MouseMoveEvent {
                        position,
                        pressed_button: None,
                        modifiers: Modifiers::default(),
                    }),
                    cx,
                );
            })
            .expect("event");
        self.settle();
    }
}

const MIXED: &str =
    r#"[{k: "a", v: 1}, {k: "b", v: null}, {k: "c", v: "x"}, {k: "d"}, {k: "e", v: 2}]"#;

/// Given records whose `y` is null, text or missing beside two numbers, when the chart is
/// drawn, then the numbers are drawn, the null and the missing one are gaps in their place,
/// and one warning on the chart counts the text one, left out.
fn records_without_a_number_are_left_out_with_one_warning() {
    let mut s = Shown::of(&format!(
        r#"<Chart type="bar" data={{{MIXED}}} x="k" y="v" />
           <Chart type="pie" data={{{MIXED}}} x="k" y="v" />"#
    ));
    // Every record given is counted, the ones left out too.
    assert_eq!(s.shown("Chart", 0), "4 points of 5");
    assert_eq!(s.shown("Chart", 1), "2 points of 5");
    assert_eq!(
        s.warnings(),
        [
            "data: 1 record without a number left out",
            "data: 3 records without a number left out"
        ],
        "one warning per chart, not one per record"
    );
}

/// Given a pie with a slice below zero and one of thirty slices, when drawn, then the slice
/// below zero is drawn as nothing with a warning, and the thirty fold into twelve and one
/// "Other" with none.
fn a_pie_refuses_slices_below_zero_and_folds_its_tail() {
    let many: Vec<String> = (1..=30)
        .map(|i| format!("{{k: \"s{i}\", v: {i}}}"))
        .collect();
    let mut s = Shown::of(&format!(
        r#"<Chart type="pie" data={{[{{k: "a", v: 5}}, {{k: "b", v: -2}}, {{k: "c", v: 3}}]}} x="k" y="v" />
           <Chart type="donut" data={{[{}]}} x="k" y="v" legend />"#,
        many.join(", ")
    ));
    assert_eq!(s.shown("Chart", 0), "3 points");
    assert_eq!(s.warnings(), ["data: 1 slice below zero drawn as nothing"]);
    let folded = s.shown("Chart", 1);
    assert!(folded.starts_with("13 points of 30: s1, s2"), "{folded}");
    assert!(folded.ends_with("s12, Other"), "{folded}");
}

/// Given charts with no records, data that is no list, a pie of zeros and a field no record
/// has, when drawn, then each says "No data"; only the missing field is a warning.
fn a_chart_with_nothing_to_draw_says_no_data() {
    let mut s = Shown::of(
        r#"<Chart type="bar" data={[]} x="k" y="v" />
           <Chart type="line" data={42} x="k" y="v" />
           <Chart type="pie" data={[{k: "a", v: 0}, {k: "b", v: 0}]} x="k" y="v" />
           <Chart type="bar" data={[{k: "a", v: 0}, {k: "b", v: 0}]} x="k" y="v" />
           <Chart type="bar" data={[{k: "a", v: 1}]} x="k" y="nope" />"#,
    );
    for nth in [0, 1, 2, 4] {
        assert_eq!(s.shown("Chart", nth), "No data", "chart {nth}");
    }
    assert_eq!(s.shown("Chart", 3), "2 points", "zeros are numbers");
    assert_eq!(s.warnings(), ["data: no record has the field 'nope'"]);
}

/// Given a scatter chart with a `size` field and a record whose `x` is text, when drawn, then
/// the other records draw, the text one is left out with a warning, and the pointer on a dot
/// shows its values.
fn a_scatter_chart_sizes_its_dots_and_shows_values_under_the_pointer() {
    let mut s = Shown::of(
        r#"<Chart type="scatter" data={[{a: 1, b: 2, c: 1}, {a: 5, b: 9, c: 40}, {a: "x", b: 3, c: 2}]} x="a" y="b" size="c" />"#,
    );
    assert_eq!(s.shown("Chart", 0), "2 points of 3");
    assert_eq!(s.warnings(), ["data: 1 record without a number left out"]);
    let (plot, tip) = s.plot_ids(0);
    let at = s.found(plot).expect("the plot");
    // Far from both dots, in the plot's middle: nothing to show.
    s.move_to(at.center());
    assert!(s.found(tip.clone()).is_none());
    // The pointer swept over the plot finds a dot somewhere.
    let mut hit = false;
    for i in 0..60 {
        for j in 0..20 {
            let p = point(
                at.origin.x + at.size.width * (i as f32 / 60.),
                at.origin.y + at.size.height * (j as f32 / 20.),
            );
            s.move_to(p);
            if s.found(tip.clone()).is_some() {
                hit = true;
                break;
            }
        }
        if hit {
            break;
        }
    }
    assert!(hit, "no dot showed its values");
}

/// Given a chart of two series, when the pointer is over its plot, then a box of values
/// shows; when it leaves, the box goes.
fn the_pointer_over_a_chart_of_several_series_shows_the_values_there() {
    let mut s = Shown::of(
        r#"<Chart type="bar" data={[{m: "Jan", a: 1, b: 2}, {m: "Feb", a: 3, b: 1}]} x="m" y={["a", "b"]} />
           <Text>Below</Text>"#,
    );
    let (plot, tip) = s.plot_ids(0);
    let at = s.found(plot).expect("the plot");
    s.move_to(at.center());
    assert!(s.found(tip.clone()).is_some(), "values under the pointer");
    s.move_to(point(
        at.center().x,
        at.origin.y + at.size.height + px(200.),
    ));
    assert!(s.found(tip).is_none(), "gone once the pointer left");
}

/// Given a chart of three series, when the reader presses a legend entry, then that series
/// is hidden; a second press shows it; hiding every one says how to show them again.
fn a_legend_press_hides_and_shows_its_series() {
    let mut s = Shown::of(
        r#"<Chart type="line" data={[{m: "Jan", a: 1, b: 2, c: 3}]} x="m" y={["a", "b", "c"]} />"#,
    );
    assert_eq!(s.shown("Chart", 0), "1 points, 3 series: a, b, c");
    s.press_key(0, 1);
    assert_eq!(
        s.shown("Chart", 0),
        "1 points, 3 series: a, b, c (b hidden)"
    );
    s.press_key(0, 1);
    assert_eq!(s.shown("Chart", 0), "1 points, 3 series: a, b, c");
    for i in 0..3 {
        s.press_key(0, i);
    }
    let all = s.shown("Chart", 0);
    assert!(all.ends_with("(a, b, c hidden)"), "{all}");
}

/// Given a badge tone and an icon color from expressions outside their lists, when drawn,
/// then each draws its fallback with a warning that names the word; known words give none.
fn tone_and_palette_words_from_expressions_are_checked() {
    let mut s = Shown::of(
        r#"<Badge label="A" tone={local.n > 0 ? "purple" : "info"} />
           <Icon name="star" color={local.n > 0 ? "teal" : "blue"} />
           <Badge label="B" tone={local.n > 0 ? "success" : "info"} />"#,
    );
    let w = s.warnings();
    assert_eq!(w.len(), 2, "{w:?}");
    assert!(
        w[0].contains("'purple' is not a tone; neutral is drawn"),
        "{w:?}"
    );
    assert!(
        w[1].contains("'teal' is not a palette color; chart-1 is drawn"),
        "{w:?}"
    );
}

/// Given progress bars of 0 / 0, null, text, 250 and -4, when drawn, then the unknown
/// ones note no number (they move as still unknown); above 100 is full, below 0 empty.
fn unknown_progress_values_are_indeterminate() {
    let mut s = Shown::of(
        r#"<Progress value={0 / 0} />
           <Progress value={null} />
           <Progress value={"lots"} />
           <Progress value={250} />
           <Progress value={-4} />"#,
    );
    let got: Vec<String> = (0..5).map(|i| s.shown("Progress", i)).collect();
    assert_eq!(got, ["", "", "", "100", "0"]);
}

const TESTS: &[(&str, fn())] = &[
    (
        "records_without_a_number_are_left_out_with_one_warning",
        records_without_a_number_are_left_out_with_one_warning,
    ),
    (
        "a_pie_refuses_slices_below_zero_and_folds_its_tail",
        a_pie_refuses_slices_below_zero_and_folds_its_tail,
    ),
    (
        "a_chart_with_nothing_to_draw_says_no_data",
        a_chart_with_nothing_to_draw_says_no_data,
    ),
    (
        "a_scatter_chart_sizes_its_dots_and_shows_values_under_the_pointer",
        a_scatter_chart_sizes_its_dots_and_shows_values_under_the_pointer,
    ),
    (
        "the_pointer_over_a_chart_of_several_series_shows_the_values_there",
        the_pointer_over_a_chart_of_several_series_shows_the_values_there,
    ),
    (
        "a_legend_press_hides_and_shows_its_series",
        a_legend_press_hides_and_shows_its_series,
    ),
    (
        "tone_and_palette_words_from_expressions_are_checked",
        tone_and_palette_words_from_expressions_are_checked,
    ),
    (
        "unknown_progress_values_are_indeterminate",
        unknown_progress_values_are_indeterminate,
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
