// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for `DatePicker`: with `range` it shows and stores the record
//! {start, end} of a first and a last day, `min` and `max` keep the days to pick between
//! them and stop a `Form`, and one day is still picked as before.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use chrono::NaiveDate;
use ui::{
    AnyWindowHandle, AppContext, Bounds, ElementId, Entity, HeadlessAppContext, WindowBounds,
    WindowOptions,
    assets::AllAssets,
    component::{
        calendar::Date,
        date_picker::{DatePickerEvent, DatePickerState, DateTime},
    },
    px, size,
    test::{TestQueryExt, TestWindowExt},
};
use views_expr::{Value, parse_date};
use views_gpui::ViewPane;
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, MemoryStore, REQUIRED_TEXT};

const SRC: &str = r#"<View version="0.1" local={{ span: {start: "2026-03-10", end: "2026-03-12"}, wide: true, one: "2026-03-04", n: 0, last: null }}>
  <DatePicker bind={local.span} range={local.wide} label="Stay" min="2026-03-01" max="2026-03-31" onChange={set(local.n, local.n + 1); set(local.last, event)} />
  <DatePicker bind={local.one} label="Day" onChange={set(local.n, local.n + 1)} />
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

    fn state(&mut self, nth: usize) -> Entity<DatePickerState> {
        let (pane, id) = (self.pane.clone(), self.node("DatePicker", nth));
        self.cx
            .update(|cx| pane.read(cx).date_picker(id).expect("date picker"))
    }

    /// The element of the `nth` picker, which says what it holds and whether it is open.
    fn picker(&mut self, nth: usize) -> ElementId {
        ElementId::from(("date-picker", self.state(nth).entity_id()))
    }

    /// What the `nth` picker shows, as the reader's tools hear it.
    fn value(&mut self, nth: usize) -> Option<String> {
        let id = self.picker(nth);
        self.window(|window, _| window.find(id).value().map(str::to_string))
    }

    fn is_open(&mut self, nth: usize) -> bool {
        let id = self.picker(nth);
        self.window(|window, _| window.find(id).expanded() == Some(true))
    }

    fn open(&mut self, nth: usize) {
        let id = self.picker(nth);
        self.window(|window, cx| window.click(id, cx));
    }

    /// Press a day in the open calendar, given as "YYYY-MM-DD".
    fn day(&mut self, day: &str) {
        let at = self.window(|window, _| {
            let all = window.find_all_by_label(day);
            all.iter()
                .find(|e| e.visible())
                .expect("day")
                .bounds()
                .center()
        });
        self.window(|window, cx| window.drag(at, at, cx));
    }

    /// Tell the `nth` picker's owner that it holds `v`, as the picker itself does.
    fn emit(&mut self, nth: usize, v: DateTime) {
        let state = self.state(nth);
        self.window(move |_, cx| state.update(cx, |_, cx| cx.emit(DatePickerEvent::Change(v))));
    }

    fn held(&mut self, nth: usize) -> Date {
        let state = self.state(nth);
        self.cx.update(|cx| state.read(cx).date())
    }

    fn shown(&mut self, nth: usize) -> String {
        let (pane, id) = (self.pane.clone(), self.node("DatePicker", nth));
        self.cx
            .update(|cx| pane.read(cx).shown(id).unwrap_or_default().to_string())
    }
}

fn naive(s: &str) -> NaiveDate {
    s.parse().expect("date")
}

fn date(s: &str) -> Value {
    Value::Date(parse_date(s).expect("date"))
}

/// The record a picker of a first and a last day stores.
fn span(start: &str, end: &str) -> Value {
    let both = [("start", date(start)), ("end", date(end))];
    Value::map(both.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// The range `SRC` declares, written as text.
fn declared() -> Value {
    let both = [("start", "2026-03-10"), ("end", "2026-03-12")];
    Value::map(
        both.into_iter()
            .map(|(k, v)| (k.to_string(), Value::str(v)))
            .collect(),
    )
}

fn at(s: &str) -> Option<chrono::NaiveDateTime> {
    Some(naive(s).and_hms_opt(0, 0, 0).expect("midnight"))
}

fn the_picker_shows_the_bound_range() {
    let mut s = Shown::of(SRC);
    assert_eq!(
        s.held(0),
        Date::Range(Some(naive("2026-03-10")), Some(naive("2026-03-12")))
    );
    assert_eq!(s.value(0).as_deref(), Some("2026/03/10 - 2026/03/12"));
    assert_eq!(s.shown(0), "2026-03-10 to 2026-03-12");
    // Dates stored as dates show the same.
    s.set("span", span("2026-03-02", "2026-03-03"));
    assert_eq!(s.value(0).as_deref(), Some("2026/03/02 - 2026/03/03"));
    // A last day before the first is no range.
    s.set("span", span("2026-03-05", "2026-03-04"));
    assert_eq!(s.held(0), Date::Range(None, None));
    assert_eq!((s.value(0), s.shown(0)), (None, String::new()));
    assert_eq!(s.local("n"), Value::Num(0.0));
}

fn choosing_a_range_stores_the_record_once() {
    let mut s = Shown::of(SRC);
    s.open(0);
    assert!(s.is_open(0));
    s.day("2026-03-15");
    // The first day alone is no value yet.
    assert_eq!(s.local("span"), declared());
    assert_eq!(s.local("n"), Value::Num(0.0));
    s.day("2026-03-20");
    assert_eq!(s.local("span"), span("2026-03-15", "2026-03-20"));
    assert_eq!(
        (s.local("n"), s.local("last")),
        (Value::Num(1.0), span("2026-03-15", "2026-03-20"))
    );
    assert!(!s.is_open(0));
    assert_eq!(s.value(0).as_deref(), Some("2026/03/15 - 2026/03/20"));
    // One end only, told by the picker, still stores nothing.
    s.emit(0, DateTime::Range(at("2026-03-01"), None));
    s.emit(0, DateTime::Range(None, at("2026-03-02")));
    assert_eq!(s.local("span"), span("2026-03-15", "2026-03-20"));
    // The same range again is no change.
    s.emit(0, DateTime::Range(at("2026-03-15"), at("2026-03-20")));
    assert_eq!(s.local("n"), Value::Num(1.0));
}

fn clearing_stores_null() {
    let mut s = Shown::of(SRC);
    let scope = s.picker(0);
    s.window(|window, cx| window.within(scope).click("clean", cx));
    assert_eq!(s.local("span"), Value::Null);
    assert_eq!(
        (s.local("n"), s.local("last")),
        (Value::Num(1.0), Value::Null)
    );
    assert_eq!(s.value(0), None);
    assert_eq!(s.held(0), Date::Range(None, None));
}

fn switching_range_builds_the_picker_again() {
    let mut s = Shown::of(SRC);
    let before = s.state(0).entity_id();
    s.set("wide", Value::Bool(false));
    assert_ne!(s.state(0).entity_id(), before);
    // A record is no single day.
    assert_eq!(s.held(0), Date::Single(None));
    assert_eq!(s.value(0), None);
    s.set("span", date("2026-03-09"));
    assert_eq!(s.value(0).as_deref(), Some("2026/03/09"));
    s.set("wide", Value::Bool(true));
    assert_eq!(s.held(0), Date::Range(None, None));
    s.set("span", span("2026-03-09", "2026-03-11"));
    assert_eq!(s.value(0).as_deref(), Some("2026/03/09 - 2026/03/11"));
    assert_eq!(s.local("n"), Value::Num(0.0));
}

fn one_day_is_picked_as_before() {
    let mut s = Shown::of(SRC);
    // Text that reads as a day.
    assert_eq!(s.held(1), Date::Single(Some(naive("2026-03-04"))));
    assert_eq!(s.value(1).as_deref(), Some("2026/03/04"));
    assert_eq!(s.shown(1), "2026-03-04");
    s.open(1);
    s.day("2026-03-05");
    assert_eq!(s.local("one"), date("2026-03-05"));
    assert_eq!(s.local("n"), Value::Num(1.0));
    assert!(!s.is_open(1));
    s.set("one", date("2026-03-20"));
    assert_eq!(s.value(1).as_deref(), Some("2026/03/20"));
    s.set("one", Value::str("soon"));
    assert_eq!((s.value(1), s.shown(1)), (None, String::new()));
    assert_eq!(s.local("n"), Value::Num(1.0));
}

fn days_outside_min_and_max_cannot_be_picked() {
    let mut s = Shown::of(SRC);
    s.open(0);
    s.day("2026-03-20");
    // April shows beside March but is past the latest day.
    s.day("2026-04-02");
    assert_eq!(s.local("span"), declared());
    assert_eq!(s.local("n"), Value::Num(0.0));
    s.day("2026-03-31");
    assert_eq!(s.local("span"), span("2026-03-20", "2026-03-31"));
    // The calendar does not page back past the first day.
    s.open(0);
    s.window(|window, cx| window.click("calendar-prev", cx));
    assert!(s.window(|window, _| window.try_find_by_label("2026-02-15").is_none()));
}

const FORM: &str = r#"<View version="0.1" local={{ a: {start: "2026-02-20", end: "2026-03-05"}, b: {start: "2026-03-20", end: "2026-04-02"}, c: null, d: "2026-02-01", sent: 0 }}>
  <Form onSubmit={set(local.sent, local.sent + 1)}>
    <DatePicker bind={local.a} range label="A" min="2026-03-01" max="2026-03-31" />
    <DatePicker bind={local.b} range label="B" min="2026-03-01" max="2026-03-31" />
    <DatePicker bind={local.c} range label="C" required />
    <DatePicker bind={local.d} label="D" min="2026-03-01" />
    <Button type="submit">Send</Button>
    <Button type="reset">Start over</Button>
  </Form>
</View>"#;

impl Shown {
    fn press_button(&mut self, nth: usize) {
        let (pane, id) = (self.pane.clone(), self.node("Button", nth));
        self.cx
            .update(|cx| pane.update(cx, |p, cx| p.press(id, cx)));
        self.frames();
    }

    fn error(&mut self, nth: usize) -> Option<String> {
        let (pane, id) = (self.pane.clone(), self.node("DatePicker", nth));
        self.cx
            .update(|cx| pane.read(cx).field(id).and_then(|n| n.error.clone()))
    }
}

fn a_form_stops_the_submit_on_a_missing_or_outside_range() {
    let mut s = Shown::of(FORM);
    s.press_button(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    assert_eq!(s.error(0).as_deref(), Some("Pick 2026-03-01 or later."));
    assert_eq!(s.error(1).as_deref(), Some("Pick 2026-03-31 or earlier."));
    assert_eq!(s.error(2).as_deref(), Some(REQUIRED_TEXT));
    assert_eq!(s.error(3).as_deref(), Some("Pick 2026-03-01 or later."));
    // A range picked inside the days takes the error away.
    s.open(0);
    s.day("2026-03-02");
    s.day("2026-03-06");
    assert_eq!(s.local("a"), span("2026-03-02", "2026-03-06"));
    assert_eq!(s.error(0), None);
    s.set("b", span("2026-03-20", "2026-03-31"));
    s.set("c", span("2026-01-01", "2026-01-02"));
    s.set("d", date("2026-03-01"));
    s.press_button(0);
    assert_eq!(s.local("sent"), Value::Num(1.0));
    assert_eq!((s.error(1), s.error(2), s.error(3)), (None, None, None));
}

fn a_reset_puts_the_declared_range_back() {
    let mut s = Shown::of(FORM);
    s.set("c", span("2026-01-01", "2026-01-02"));
    s.set("a", Value::Null);
    s.press_button(1);
    assert_eq!(s.local("c"), Value::Null);
    assert_eq!(s.value(2), None);
    assert_eq!(s.value(0).as_deref(), Some("2026/02/20 - 2026/03/05"));
}

fn a_day_the_calendar_cannot_hold_shows_nothing() {
    const FAR: &str = r#"<View version="0.1" local={{ x: null, y: null, lo: null }}>
  <Form>
    <DatePicker bind={local.x} min={local.lo} />
    <DatePicker bind={local.y} range max={local.lo} />
    <Button type="submit">Send</Button>
  </Form>
</View>"#;
    let mut s = Shown::of(FAR);
    for far in [i64::MAX, i64::MIN, 1 << 40, -(1 << 40)] {
        s.set("x", Value::Date(far));
        s.set("y", {
            let both = [("start", Value::Date(0)), ("end", Value::Date(far))];
            Value::map(both.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
        });
        s.set("lo", Value::Date(far));
        assert_eq!(s.held(0), Date::Single(None), "{far}");
        assert_eq!(s.value(0), None, "{far}");
        s.press_button(0);
    }
    // A limit the calendar cannot hold limits nothing.
    s.set("x", date("2026-03-04"));
    s.set("y", span("2026-03-04", "2026-03-05"));
    for far in [i64::MAX, i64::MIN] {
        s.set("lo", Value::Date(far));
        s.press_button(0);
        assert_eq!(s.value(0).as_deref(), Some("2026/03/04"));
        assert_eq!(s.value(1).as_deref(), Some("2026/03/04 - 2026/03/05"));
    }
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "the_picker_shows_the_bound_range",
        the_picker_shows_the_bound_range,
    ),
    (
        "choosing_a_range_stores_the_record_once",
        choosing_a_range_stores_the_record_once,
    ),
    ("clearing_stores_null", clearing_stores_null),
    (
        "switching_range_builds_the_picker_again",
        switching_range_builds_the_picker_again,
    ),
    ("one_day_is_picked_as_before", one_day_is_picked_as_before),
    (
        "days_outside_min_and_max_cannot_be_picked",
        days_outside_min_and_max_cannot_be_picked,
    ),
    (
        "a_form_stops_the_submit_on_a_missing_or_outside_range",
        a_form_stops_the_submit_on_a_missing_or_outside_range,
    ),
    (
        "a_reset_puts_the_declared_range_back",
        a_reset_puts_the_declared_range_back,
    ),
    (
        "a_day_the_calendar_cannot_hold_shows_nothing",
        a_day_the_calendar_cannot_hold_shows_nothing,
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
