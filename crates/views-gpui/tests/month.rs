// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for `MonthPicker`: the button shows the bound month, the grid opens on
//! its year, a press on a month stores "YYYY-MM" text, `min` and `max` switch months and
//! years off, and inside a `Form` the month is required, kept between both, and put back by
//! a reset.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets,
    px, size,
    test::{ElementSnapshot, TestWindowExt},
};
use views_expr::Value;
use views_gpui::{MonthPart, ViewPane};
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, Frame, MemoryStore, REQUIRED_TEXT};

/// 2026-11-14 23:30 UTC: the time the host gives.
const NOW: f64 = 1_794_699_000.0;

const SRC: &str = r#"<View version="0.1" local={{ m: "2027-03", none: null, bound: "2027-03", off: "2027-01", lo: "2026-09", hi: "2027-05", n: 0, last: null }}>
  <MonthPicker bind={local.m} label="Month" onChange={set(local.n, local.n + 1); set(local.last, event)} />
  <MonthPicker bind={local.none} label="Any" placeholder="No month yet" />
  <MonthPicker bind={local.bound} label="Bound" min={local.lo} max={local.hi} required />
  <MonthPicker bind={local.off} label="Off" disabled onChange={set(local.n, local.n + 1)} />
</View>"#;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn of(src: &'static str) -> Self {
        Self::hosted(src, FixtureHost::default().with_time(NOW, 0))
    }

    fn hosted(src: &'static str, host: FixtureHost) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let host = Rc::new(host);
        let (h, pane) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(720.), px(900.)),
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
        s.frames();
        s
    }

    fn frames(&mut self) {
        for _ in 0..4 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    fn window<R>(&mut self, act: impl FnOnce(&mut ui::Window, &mut ui::App) -> R) -> R {
        let r = self
            .cx
            .update_window(self.h, |_, window, cx| act(window, cx))
            .expect("window");
        self.frames();
        r
    }

    fn local(&mut self, field: &str) -> Value {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).runtime().get(&["local".into(), field.into()]))
    }

    /// Set a field of local state, as an action of the view does.
    fn set(&mut self, field: &str, v: Value) {
        let (pane, path) = (self.pane.clone(), ["local".into(), field.into()]);
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.runtime().set(&path, v).expect("set");
                cx.notify();
            })
        });
        self.frames();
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

    fn id(&mut self, nth: usize, part: MonthPart) -> ui::ElementId {
        let (pane, id) = (self.pane.clone(), self.node("MonthPicker", nth));
        self.cx
            .update(|cx| pane.read(cx).month_part_id(id, &Frame::root(), part))
    }

    /// Press a part of the `nth` picker: its button, a year button, a month or "Clear".
    fn press(&mut self, nth: usize, part: MonthPart) {
        let id = self.id(nth, part);
        self.window(|window, cx| window.click(id, cx));
    }

    /// A part of the `nth` picker as the reader's tools see it; nothing while it is not drawn.
    fn part(&mut self, nth: usize, part: MonthPart) -> Option<ElementSnapshot> {
        let id = self.id(nth, part);
        self.window(|window, _| window.try_find(id))
    }

    fn off(&mut self, nth: usize, part: MonthPart) -> bool {
        self.part(nth, part).expect("part").disabled() == Some(true)
    }

    /// The year the open grid of the `nth` picker shows.
    fn year(&mut self, nth: usize) -> Option<i64> {
        let (pane, id) = (self.pane.clone(), self.node("MonthPicker", nth));
        self.cx.update(|cx| pane.read(cx).month_year(id))
    }

    fn shown(&mut self, nth: usize) -> String {
        let (pane, id) = (self.pane.clone(), self.node("MonthPicker", nth));
        self.cx
            .update(|cx| pane.read(cx).shown(id).unwrap_or_default().to_string())
    }

    /// What the button of the `nth` picker says to the reader's tools.
    fn says(&mut self, nth: usize) -> String {
        let button = self.part(nth, MonthPart::Opener).expect("button");
        button.label().unwrap_or_default().to_string()
    }
}

/// Given a German reader, when the picker shows a month and its grid, then the month is
/// named in German, on the button and in the grid.
fn the_months_are_named_in_the_readers_language() {
    let ctx = views_runtime::HostContext::default().with_locale("de-DE");
    let mut s = Shown::hosted(
        SRC,
        FixtureHost::default().with_time(NOW, 0).with_context(ctx),
    );
    assert!(s.says(0).contains("März 2027"), "{}", s.says(0));
    s.press(0, MonthPart::Opener);
    let march = s.part(0, MonthPart::Month(3)).expect("March");
    assert_eq!(march.label(), Some("März 2027"));
    let may = s.part(0, MonthPart::Month(5)).expect("May");
    assert_eq!(may.label(), Some("Mai 2027"));
}

fn the_button_shows_the_bound_month() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown(0), "2027-03");
    assert_eq!(s.shown(1), "");
    assert_eq!(s.year(0), None, "the grid is closed");
    assert!(s.part(0, MonthPart::Month(3)).is_none());
    // A day stands for its month; text that is no month is none.
    s.set("m", Value::str("2026-12-24"));
    assert_eq!(s.shown(0), "2026-12");
    s.set("m", Value::str("2026-13"));
    assert_eq!(s.shown(0), "");
    s.set("m", Value::Num(7.0));
    assert_eq!(s.shown(0), "");
    assert_eq!(s.local("n"), Value::Num(0.0));
}

fn a_press_on_a_month_stores_it_and_closes_the_grid() {
    let mut s = Shown::of(SRC);
    s.press(0, MonthPart::Opener);
    assert_eq!(s.year(0), Some(2027), "it opens on the year of its month");
    s.press(0, MonthPart::Month(11));
    assert_eq!(s.local("m"), Value::str("2027-11"));
    assert_eq!(
        (s.local("n"), s.local("last")),
        (Value::Num(1.0), Value::str("2027-11"))
    );
    assert_eq!(s.year(0), None, "the grid closed");
    assert_eq!(s.shown(0), "2027-11");
    // The month that is picked already changes nothing.
    s.press(0, MonthPart::Opener);
    s.press(0, MonthPart::Month(11));
    assert_eq!(s.local("n"), Value::Num(1.0));
    assert_eq!(s.year(0), None);
}

fn the_year_buttons_turn_the_grid_and_store_nothing() {
    let mut s = Shown::of(SRC);
    s.press(0, MonthPart::Opener);
    s.press(0, MonthPart::Earlier);
    s.press(0, MonthPart::Earlier);
    assert_eq!(s.year(0), Some(2025));
    assert_eq!(s.local("m"), Value::str("2027-03"));
    s.press(0, MonthPart::Later);
    assert_eq!(s.year(0), Some(2026));
    s.press(0, MonthPart::Month(1));
    assert_eq!(s.local("m"), Value::str("2026-01"));
    assert_eq!(s.local("n"), Value::Num(1.0));
    // Escape closes the grid without a month.
    s.press(0, MonthPart::Opener);
    assert_eq!(s.year(0), Some(2026));
    s.window(|window, cx| window.press("escape", cx));
    assert_eq!(s.year(0), None);
    assert_eq!(s.local("m"), Value::str("2026-01"));
}

fn an_empty_picker_opens_on_this_year_and_can_be_cleared_again() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.says(1), "Any: No month yet");
    s.press(1, MonthPart::Opener);
    assert_eq!(s.year(1), Some(2026), "the year the host's clock is in");
    assert!(s.part(1, MonthPart::Clear).is_none(), "nothing to clear");
    s.press(1, MonthPart::Month(2));
    assert_eq!(s.local("none"), Value::str("2026-02"));
    assert_eq!(s.says(1), "Any: February 2026");
    s.press(1, MonthPart::Opener);
    s.press(1, MonthPart::Clear);
    assert_eq!(s.local("none"), Value::Null);
    assert_eq!(s.year(1), None);
    assert_eq!(s.says(1), "Any: No month yet");
}

fn months_and_years_outside_min_and_max_are_off() {
    let mut s = Shown::of(SRC);
    s.press(2, MonthPart::Opener);
    assert_eq!(s.year(2), Some(2027));
    assert!(!s.off(2, MonthPart::Month(5)));
    assert!(s.off(2, MonthPart::Month(6)));
    assert!(s.off(2, MonthPart::Later), "no month of 2028 can be picked");
    assert!(!s.off(2, MonthPart::Earlier));
    // A required month has no button that takes it away.
    assert!(s.part(2, MonthPart::Clear).is_none());
    // A press on a month that is off stores nothing and leaves the grid open.
    s.press(2, MonthPart::Month(6));
    assert_eq!(s.local("bound"), Value::str("2027-03"));
    assert_eq!(s.year(2), Some(2027));
    s.press(2, MonthPart::Earlier);
    assert_eq!(s.year(2), Some(2026));
    assert!(
        s.off(2, MonthPart::Earlier),
        "no month of 2025 can be picked"
    );
    assert!(s.off(2, MonthPart::Month(8)));
    s.press(2, MonthPart::Month(9));
    assert_eq!(s.local("bound"), Value::str("2026-09"));
    // The limits follow state: with a later `min` the grid opens inside it.
    s.set("lo", Value::str("2027-02"));
    s.press(2, MonthPart::Opener);
    assert_eq!(s.year(2), Some(2027));
    assert!(s.off(2, MonthPart::Month(1)));
    assert!(!s.off(2, MonthPart::Month(2)));
    assert!(s.off(2, MonthPart::Earlier));
}

fn a_disabled_picker_does_not_open() {
    let mut s = Shown::of(SRC);
    assert!(s.off(3, MonthPart::Opener));
    s.press(3, MonthPart::Opener);
    assert_eq!(s.year(3), None);
    assert!(s.part(3, MonthPart::Month(1)).is_none());
    assert_eq!(s.local("off"), Value::str("2027-01"));
    assert_eq!(s.local("n"), Value::Num(0.0));
}

fn each_row_of_a_loop_has_its_own_grid() {
    let mut s = Shown::of(
        r#"<View version="0.1" local={{ rows: [{ m: "2027-03" }, { m: "2030-07" }] }}>
  <For each={local.rows}><MonthPicker bind={item.m} /></For>
</View>"#,
    );
    let (pane, id, each) = (s.pane.clone(), s.node("MonthPicker", 0), s.node("For", 0));
    let frames =
        s.cx.update(|cx| pane.read(cx).runtime().for_frames(each, &Frame::root()));
    let part = |s: &mut Shown, row: usize, part: MonthPart| {
        let (pane, f) = (pane.clone(), frames[row].clone());
        s.cx.update(|cx| pane.read(cx).month_part_id(id, &f, part))
    };
    let opener = part(&mut s, 1, MonthPart::Opener);
    s.window(|window, cx| window.click(opener, cx));
    assert_eq!(s.year(0), Some(2030));
    let (first, second) = (
        part(&mut s, 0, MonthPart::Month(8)),
        part(&mut s, 1, MonthPart::Month(8)),
    );
    assert!(s.window(|window, _| window.try_find(first)).is_none());
    s.window(|window, cx| window.click(second, cx));
    let rows = s.local("rows");
    let months: Vec<String> = rows
        .as_list()
        .expect("rows")
        .iter()
        .map(|r| r.field("m").to_text())
        .collect();
    assert_eq!(months, ["2027-03", "2030-08"]);
}

const FORM: &str = r#"<View version="0.1" local={{ a: null, b: "2026-01", c: "2027-09", sent: 0 }}>
<Form onSubmit={set(local.sent, local.sent + 1)}>
  <MonthPicker bind={local.a} label="A" required />
  <MonthPicker bind={local.b} label="B" min="2026-03" />
  <MonthPicker bind={local.c} label="C" max="2027-06-30" />
  <Button type="submit">Send</Button>
  <Button type="reset">Reset</Button>
</Form></View>"#;

impl Shown {
    fn button(&mut self, nth: usize) {
        let (pane, id) = (self.pane.clone(), self.node("Button", nth));
        self.cx
            .update(|cx| pane.update(cx, |p, cx| p.press(id, cx)));
        self.frames();
    }

    fn error(&mut self, nth: usize) -> Option<String> {
        let (pane, id) = (self.pane.clone(), self.node("MonthPicker", nth));
        self.cx
            .update(|cx| pane.read(cx).field(id).and_then(|n| n.error.clone()))
    }
}

fn a_form_stops_the_submit_on_a_missing_or_outside_month() {
    let mut s = Shown::of(FORM);
    s.button(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    assert_eq!(s.error(0).as_deref(), Some(REQUIRED_TEXT));
    assert_eq!(s.error(1).as_deref(), Some("Pick March 2026 or later."));
    assert_eq!(s.error(2).as_deref(), Some("Pick June 2027 or earlier."));
    s.press(0, MonthPart::Opener);
    s.press(0, MonthPart::Month(4));
    assert_eq!(s.local("a"), Value::str("2026-04"));
    assert_eq!(s.error(0), None);
    // The grid of a month outside its limit opens inside them.
    s.press(1, MonthPart::Opener);
    assert_eq!(s.year(1), Some(2026));
    assert!(s.off(1, MonthPart::Month(2)));
    s.press(1, MonthPart::Month(3));
    assert_eq!(s.error(1), None);
    s.button(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    s.press(2, MonthPart::Opener);
    assert!(s.off(2, MonthPart::Month(7)));
    s.press(2, MonthPart::Month(6));
    assert_eq!(s.error(2), None);
    s.button(0);
    assert_eq!(s.local("sent"), Value::Num(1.0));
}

fn a_reset_puts_the_declared_months_back() {
    let mut s = Shown::of(FORM);
    s.press(0, MonthPart::Opener);
    s.press(0, MonthPart::Month(4));
    s.press(1, MonthPart::Opener);
    s.press(1, MonthPart::Month(5));
    assert_eq!(
        (s.local("a"), s.local("b")),
        (Value::str("2026-04"), Value::str("2026-05"))
    );
    s.button(1);
    assert_eq!(
        (s.local("a"), s.local("b")),
        (Value::Null, Value::str("2026-01"))
    );
    assert_eq!((s.shown(0), s.shown(1)), (String::new(), "2026-01".into()));
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "the_months_are_named_in_the_readers_language",
        the_months_are_named_in_the_readers_language,
    ),
    (
        "the_button_shows_the_bound_month",
        the_button_shows_the_bound_month,
    ),
    (
        "a_press_on_a_month_stores_it_and_closes_the_grid",
        a_press_on_a_month_stores_it_and_closes_the_grid,
    ),
    (
        "the_year_buttons_turn_the_grid_and_store_nothing",
        the_year_buttons_turn_the_grid_and_store_nothing,
    ),
    (
        "an_empty_picker_opens_on_this_year_and_can_be_cleared_again",
        an_empty_picker_opens_on_this_year_and_can_be_cleared_again,
    ),
    (
        "months_and_years_outside_min_and_max_are_off",
        months_and_years_outside_min_and_max_are_off,
    ),
    (
        "a_disabled_picker_does_not_open",
        a_disabled_picker_does_not_open,
    ),
    (
        "each_row_of_a_loop_has_its_own_grid",
        each_row_of_a_loop_has_its_own_grid,
    ),
    (
        "a_form_stops_the_submit_on_a_missing_or_outside_month",
        a_form_stops_the_submit_on_a_missing_or_outside_month,
    ),
    (
        "a_reset_puts_the_declared_months_back",
        a_reset_puts_the_declared_months_back,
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
