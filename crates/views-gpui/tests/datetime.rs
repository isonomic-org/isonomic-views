// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for `DatePicker time`: the picker shows the day and the time of day the
//! bound text holds, a press on a day or a change of the time stores text like
//! "2027-03-14T09:30", and inside a `Form` the limits are checked to the minute.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use chrono::NaiveDateTime;
use ui::{
    AnyWindowHandle, AppContext, Bounds, ElementId, Entity, HeadlessAppContext, WindowBounds,
    WindowOptions,
    assets::AllAssets,
    component::date_picker::{DatePickerEvent, DatePickerState, DateTime},
    px, size,
    test::{TestQueryExt, TestWindowExt},
};
use views_expr::{Value, parse_date};
use views_gpui::ViewPane;
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, MemoryStore, REQUIRED_TEXT};

/// 2026-11-14 23:30 UTC: the time the host gives.
const NOW: f64 = 1_794_699_000.0;

const SRC: &str = r#"<View version="0.1" local={{ at: "2027-03-14T09:30", none: null, pm: "2027-03-14T14:05", day: "2027-03-14", timed: true, n: 0, last: null }}>
  <DatePicker time bind={local.at} label="Starts" onChange={set(local.n, local.n + 1); set(local.last, event)} />
  <DatePicker time bind={local.none} label="Ends" />
  <DatePicker time hours="12" bind={local.pm} label="Twelve" />
  <DatePicker time={local.timed} bind={local.day} label="Day" />
  <DatePicker time range bind={local.none} label="Span" />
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
        let host = Rc::new(FixtureHost::default().with_time(NOW, 0));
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

    /// Press a part of the time field in the open calendar ("hour", "minute" or "period")
    /// and type `keys` into it.
    fn type_time(&mut self, part: &'static str, keys: &[&'static str]) {
        self.window(|window, cx| window.within("time").click(part, cx));
        for key in keys {
            self.window(|window, cx| window.press(key, cx));
        }
    }

    /// Tell the `nth` picker's owner that it holds `v`, as the picker itself does.
    fn emit(&mut self, nth: usize, v: DateTime) {
        let state = self.state(nth);
        self.window(move |_, cx| state.update(cx, |_, cx| cx.emit(DatePickerEvent::Change(v))));
    }

    /// The day and the time the `nth` picker holds, as "YYYY-MM-DD HH:MM".
    fn held(&mut self, nth: usize) -> Option<String> {
        let state = self.state(nth);
        let at = self.cx.update(|cx| state.read(cx).date_time().start());
        at.map(|at| at.format("%Y-%m-%d %H:%M").to_string())
    }

    fn shown(&mut self, nth: usize) -> String {
        let (pane, id) = (self.pane.clone(), self.node("DatePicker", nth));
        self.cx
            .update(|cx| pane.read(cx).shown(id).unwrap_or_default().to_string())
    }
}

fn at(s: &str) -> DateTime {
    let at = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").expect("date and time");
    DateTime::Single(Some(at))
}

fn the_picker_shows_the_bound_day_and_time() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.held(0).as_deref(), Some("2027-03-14 09:30"));
    assert_eq!(s.value(0).as_deref(), Some("2027/03/14 09:30"));
    assert_eq!(s.shown(0), "2027-03-14 09:30");
    // A 12-hour clock shows the same time with its period.
    assert_eq!(s.held(2).as_deref(), Some("2027-03-14 14:05"));
    assert_eq!(s.value(2).as_deref(), Some("2027/03/14 02:05 PM"));
    // A day without a time is that day at midnight; nothing is stored for it.
    assert_eq!(s.held(3).as_deref(), Some("2027-03-14 00:00"));
    assert_eq!(s.local("day"), Value::str("2027-03-14"));
    assert_eq!(s.held(1), None);
    assert_eq!(s.shown(1), "");
    assert_eq!(s.local("n"), Value::Num(0.0));
}

fn a_press_on_a_day_keeps_the_time_and_the_calendar_open() {
    let mut s = Shown::of(SRC);
    s.open(0);
    assert!(s.is_open(0));
    s.day("2027-03-20");
    assert_eq!(s.local("at"), Value::str("2027-03-20T09:30"));
    assert_eq!(
        (s.local("n"), s.local("last")),
        (Value::Num(1.0), Value::str("2027-03-20T09:30"))
    );
    assert!(s.is_open(0), "the calendar stays open for the time");
    // A second press on the day that is picked closes it and stores nothing new.
    s.day("2027-03-20");
    assert!(!s.is_open(0));
    assert_eq!(s.local("n"), Value::Num(1.0));
    assert_eq!(s.value(0).as_deref(), Some("2027/03/20 09:30"));
}

fn typing_a_time_stores_it_with_the_day() {
    let mut s = Shown::of(SRC);
    s.open(0);
    s.type_time("hour", &["1", "6"]);
    assert_eq!(s.local("at"), Value::str("2027-03-14T16:30"));
    s.type_time("minute", &["4", "5"]);
    assert_eq!(s.local("at"), Value::str("2027-03-14T16:45"));
    assert_eq!(s.local("last"), Value::str("2027-03-14T16:45"));
    assert!(s.is_open(0));
    assert_eq!(s.held(0).as_deref(), Some("2027-03-14 16:45"));
}

fn an_empty_picker_takes_a_day_at_midnight_and_then_a_time() {
    let mut s = Shown::of(SRC);
    s.emit(1, at("2027-05-02 00:00"));
    assert_eq!(s.local("none"), Value::str("2027-05-02T00:00"));
    s.emit(1, at("2027-05-02 18:15"));
    assert_eq!(s.local("none"), Value::str("2027-05-02T18:15"));
    assert_eq!(s.shown(1), "2027-05-02 18:15");
    // Clearing stores nothing again.
    s.emit(1, DateTime::Single(None));
    assert_eq!(s.local("none"), Value::Null);
    assert_eq!(s.held(1), None);
}

fn the_picker_follows_the_bound_value() {
    let mut s = Shown::of(SRC);
    s.set("at", Value::str("2028-02-29 23:59:30"));
    assert_eq!(s.held(0).as_deref(), Some("2028-02-29 23:59"));
    assert_eq!(s.shown(0), "2028-02-29 23:59");
    // A date value is that day at midnight; text that is no day empties the picker.
    s.set("at", Value::Date(parse_date("2027-01-05").expect("date")));
    assert_eq!(s.held(0).as_deref(), Some("2027-01-05 00:00"));
    s.set("at", Value::str("2027-02-30T10:00"));
    assert_eq!(s.held(0), None);
    s.set("at", Value::str("soon"));
    assert_eq!(s.held(0), None);
    assert_eq!(s.shown(0), "");
    // None of this was the reader's doing.
    assert_eq!(s.local("n"), Value::Num(0.0));
    assert_eq!(s.local("at"), Value::str("soon"));
}

fn turning_the_time_off_builds_a_picker_of_days() {
    let mut s = Shown::of(SRC);
    let before = s.state(3).entity_id();
    assert_eq!(s.value(3).as_deref(), Some("2027/03/14 00:00"));
    s.set("timed", Value::Bool(false));
    assert_ne!(s.state(3).entity_id(), before);
    assert_eq!(s.value(3).as_deref(), Some("2027/03/14"));
    // Without a time a press on a day stores a date and closes the calendar.
    s.open(3);
    s.day("2027-03-16");
    assert_eq!(
        s.local("day"),
        Value::Date(parse_date("2027-03-16").expect("date"))
    );
    assert!(!s.is_open(3));
}

fn a_range_takes_days_only() {
    let mut s = Shown::of(SRC);
    let day = |d: &str| {
        let at = NaiveDateTime::parse_from_str(&format!("{d} 00:00"), "%Y-%m-%d %H:%M");
        at.ok()
    };
    s.emit(4, DateTime::Range(day("2027-03-01"), day("2027-03-04")));
    let stored = s.local("none");
    assert_eq!(
        stored.field("start"),
        Value::Date(parse_date("2027-03-01").expect("date"))
    );
    assert_eq!(
        stored.field("end"),
        Value::Date(parse_date("2027-03-04").expect("date"))
    );
}

const FORM: &str = r#"<View version="0.1" local={{ a: null, b: "2027-03-14T08:59", c: "2027-03-20T00:01", sent: 0 }}>
<Form onSubmit={set(local.sent, local.sent + 1)}>
  <DatePicker time bind={local.a} label="A" required />
  <DatePicker time bind={local.b} label="B" min="2027-03-14T09:00" />
  <DatePicker time bind={local.c} label="C" max="2027-03-19" />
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
        let (pane, id) = (self.pane.clone(), self.node("DatePicker", nth));
        self.cx
            .update(|cx| pane.read(cx).field(id).and_then(|n| n.error.clone()))
    }
}

fn a_form_checks_the_limits_to_the_minute() {
    let mut s = Shown::of(FORM);
    s.button(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    assert_eq!(s.error(0).as_deref(), Some(REQUIRED_TEXT));
    assert_eq!(
        s.error(1).as_deref(),
        Some("Pick 2027-03-14 09:00 or later.")
    );
    assert_eq!(s.error(2).as_deref(), Some("Pick 2027-03-19 or earlier."));
    s.emit(0, at("2027-03-01 12:00"));
    assert_eq!(s.error(0), None);
    s.open(1);
    s.type_time("hour", &["0", "9"]);
    assert_eq!(s.local("b"), Value::str("2027-03-14T09:59"));
    assert_eq!(s.error(1), None);
    s.button(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    // The last minute of the latest day is inside the limit.
    s.emit(2, at("2027-03-19 23:59"));
    assert_eq!(s.error(2), None);
    s.button(0);
    assert_eq!(s.local("sent"), Value::Num(1.0));
}

fn a_reset_puts_the_declared_text_back() {
    let mut s = Shown::of(FORM);
    s.emit(0, at("2027-03-01 12:00"));
    s.emit(1, at("2027-04-01 10:00"));
    s.button(1);
    assert_eq!(
        (s.local("a"), s.local("b")),
        (Value::Null, Value::str("2027-03-14T08:59"))
    );
    assert_eq!(s.held(0), None);
    assert_eq!(s.held(1).as_deref(), Some("2027-03-14 08:59"));
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "the_picker_shows_the_bound_day_and_time",
        the_picker_shows_the_bound_day_and_time,
    ),
    (
        "a_press_on_a_day_keeps_the_time_and_the_calendar_open",
        a_press_on_a_day_keeps_the_time_and_the_calendar_open,
    ),
    (
        "typing_a_time_stores_it_with_the_day",
        typing_a_time_stores_it_with_the_day,
    ),
    (
        "an_empty_picker_takes_a_day_at_midnight_and_then_a_time",
        an_empty_picker_takes_a_day_at_midnight_and_then_a_time,
    ),
    (
        "the_picker_follows_the_bound_value",
        the_picker_follows_the_bound_value,
    ),
    (
        "turning_the_time_off_builds_a_picker_of_days",
        turning_the_time_off_builds_a_picker_of_days,
    ),
    ("a_range_takes_days_only", a_range_takes_days_only),
    (
        "a_form_checks_the_limits_to_the_minute",
        a_form_checks_the_limits_to_the_minute,
    ),
    (
        "a_reset_puts_the_declared_text_back",
        a_reset_puts_the_declared_text_back,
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
