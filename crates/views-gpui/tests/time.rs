// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for `TimePicker`: the picker shows the bound time, picking an hour or
//! a minute stores "HH:MM" text on the 24-hour clock, and inside a `Form` the time is
//! required, kept between `min` and `max`, and put back by a reset.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, ElementId, Entity, HeadlessAppContext, WindowBounds,
    WindowOptions,
    assets::AllAssets,
    component::time_picker::TimePickerState,
    px, size,
    test::{ElementSnapshot, TestQueryExt, TestWindowExt},
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, MemoryStore, REQUIRED_TEXT};

const SRC: &str = r#"<View version="0.1" local={{ at: "09:30", none: null, pm: "14:05", off: "08:00", step: 15, n: 0, last: null }}>
  <TimePicker bind={local.at} label="Starts" step={local.step} onChange={set(local.n, local.n + 1); set(local.last, event)} />
  <TimePicker bind={local.none} label="Ends" />
  <TimePicker bind={local.pm} label="Twelve" hours="12" />
  <TimePicker bind={local.off} label="Off" disabled onChange={set(local.n, local.n + 1)} />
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

    fn state(&mut self, nth: usize) -> Entity<TimePickerState> {
        let (pane, id) = (self.pane.clone(), self.node("TimePicker", nth));
        self.cx
            .update(|cx| pane.read(cx).time_picker(id).expect("time picker"))
    }

    /// The time the `nth` picker holds, as "HH:MM".
    fn time(&mut self, nth: usize) -> String {
        let state = self.state(nth);
        self.cx
            .update(|cx| state.read(cx).time().format("%H:%M").to_string())
    }

    fn is_open(&mut self, nth: usize) -> bool {
        let state = self.state(nth);
        self.cx.update(|cx| state.read(cx).is_open())
    }

    /// The time field of the picker named `label`, as the reader's tools see it.
    fn field(&mut self, label: &'static str) -> ElementSnapshot {
        self.window(|window, _| window.find_by_label(label))
    }

    /// Press the button beside the `nth` picker that opens and closes its columns.
    fn toggle(&mut self, nth: usize) {
        let scope = ElementId::from(("time-picker", self.state(nth).entity_id()));
        self.window(|window, cx| window.within(scope).click("toggle", cx));
    }

    /// Press an option in the open columns: `column` is "hours", "minutes" or "period".
    fn choose(&mut self, column: &'static str, value: usize) {
        self.window(|window, cx| window.click((column, value), cx));
    }

    fn has_option(&mut self, column: &'static str, value: usize) -> bool {
        self.window(|window, _| window.try_find((column, value)).is_some())
    }

    fn shown(&mut self, nth: usize) -> String {
        let (pane, id) = (self.pane.clone(), self.node("TimePicker", nth));
        self.cx
            .update(|cx| pane.read(cx).shown(id).unwrap_or_default().to_string())
    }
}

fn the_picker_shows_the_bound_time() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.time(0), "09:30");
    assert_eq!(s.field("Starts").value(), Some("09:30"));
    assert_eq!(s.shown(0), "09:30");
    // A 12-hour clock shows the same time with its period.
    assert_eq!(s.time(2), "14:05");
    assert_eq!(s.field("Twelve").value(), Some("02:05 PM"));
    assert_eq!(s.local("n"), Value::Num(0.0));
}

fn picking_stores_the_time_and_tells_once() {
    let mut s = Shown::of(SRC);
    s.toggle(0);
    assert!(s.is_open(0));
    s.choose("hours", 11);
    assert_eq!(s.local("at"), Value::str("11:30"));
    assert_eq!(
        (s.local("n"), s.local("last")),
        (Value::Num(1.0), Value::str("11:30"))
    );
    assert!(s.is_open(0), "the columns stay open for the minute");
    s.choose("minutes", 45);
    assert_eq!(s.local("at"), Value::str("11:45"));
    assert_eq!(s.local("n"), Value::Num(2.0));
    // The hour that is chosen already changes nothing.
    s.choose("hours", 11);
    assert_eq!(s.local("n"), Value::Num(2.0));
    assert_eq!(s.field("Starts").value(), Some("11:45"));
}

fn typing_in_the_field_stores_each_time_it_leaves() {
    let mut s = Shown::of(SRC);
    let scope = ElementId::from(("time-picker", s.state(0).entity_id()));
    s.window(|window, cx| window.within(scope).click("hour", cx));
    s.window(|window, cx| window.press("1", cx));
    assert_eq!(s.local("at"), Value::str("01:30"));
    s.window(|window, cx| window.press("0", cx));
    assert_eq!(s.local("at"), Value::str("10:30"));
    assert_eq!(s.local("n"), Value::Num(2.0));
}

fn the_picker_follows_the_bound_value() {
    let mut s = Shown::of(SRC);
    s.set("at", Value::str("07:15"));
    assert_eq!(s.time(0), "07:15");
    assert_eq!(s.field("Starts").value(), Some("07:15"));
    // Seconds are dropped; text that is no time shows midnight.
    s.set("at", Value::str("18:20:59"));
    assert_eq!(s.time(0), "18:20");
    s.set("at", Value::str("late"));
    assert_eq!(s.time(0), "00:00");
    assert_eq!(s.shown(0), "");
    // None of this was the reader's doing.
    assert_eq!(s.local("n"), Value::Num(0.0));
    assert_eq!(s.local("at"), Value::str("late"));
}

fn a_field_holding_no_time_shows_midnight_and_stores_nothing() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.time(1), "00:00");
    assert_eq!(s.field("Ends").value(), Some("00:00"));
    assert_eq!(s.shown(1), "");
    s.frames();
    assert_eq!(s.local("none"), Value::Null);
    s.toggle(1);
    s.choose("hours", 3);
    assert_eq!(s.local("none"), Value::str("03:00"));
}

fn a_twelve_hour_clock_stores_the_same_text() {
    let mut s = Shown::of(SRC);
    s.toggle(2);
    // An hour keeps the afternoon.
    s.choose("hours", 5);
    assert_eq!(s.local("pm"), Value::str("17:05"));
    s.choose("period", 0);
    assert_eq!(s.local("pm"), Value::str("05:05"));
    assert_eq!(s.field("Twelve").value(), Some("05:05 AM"));
}

fn a_new_step_builds_the_picker_again() {
    let mut s = Shown::of(SRC);
    let before = s.state(0).entity_id();
    s.toggle(0);
    assert!(s.has_option("minutes", 15));
    s.toggle(0);
    s.set("step", Value::Num(30.0));
    assert_ne!(s.state(0).entity_id(), before);
    assert_eq!(s.time(0), "09:30");
    s.toggle(0);
    assert!(s.has_option("minutes", 30));
    assert!(!s.has_option("minutes", 15));
    // A step past the most the columns take lists every half hour.
    s.toggle(0);
    s.set("step", Value::Num(90.0));
    s.toggle(0);
    assert!(s.has_option("minutes", 30) && !s.has_option("minutes", 15));
    assert_eq!(s.local("n"), Value::Num(0.0));
}

fn a_disabled_picker_takes_nothing() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.field("Off").disabled(), Some(true));
    assert_eq!(s.field("Off").value(), Some("08:00"));
    s.toggle(3);
    assert!(!s.is_open(3));
    let scope = ElementId::from(("time-picker", s.state(3).entity_id()));
    s.window(|window, cx| window.within(scope).click("hour", cx));
    s.window(|window, cx| window.press("1", cx));
    assert_eq!(s.local("off"), Value::str("08:00"));
    assert_eq!(s.local("n"), Value::Num(0.0));
}

const FORM: &str = r#"<View version="0.1" local={{ a: null, b: "08:30", c: "18:00", sent: 0 }}>
  <Form onSubmit={set(local.sent, local.sent + 1)}>
    <TimePicker bind={local.a} label="A" required />
    <TimePicker bind={local.b} label="B" min="9:00" />
    <TimePicker bind={local.c} label="C" max="17:00" />
    <Button type="submit">Send</Button>
    <Button type="reset">Start over</Button>
  </Form>
</View>"#;

impl Shown {
    fn submit(&mut self, nth: usize) {
        let (pane, id) = (self.pane.clone(), self.node("Button", nth));
        self.cx
            .update(|cx| pane.update(cx, |p, cx| p.press(id, cx)));
        self.frames();
    }

    fn error(&mut self, nth: usize) -> Option<String> {
        let (pane, id) = (self.pane.clone(), self.node("TimePicker", nth));
        self.cx
            .update(|cx| pane.read(cx).field(id).and_then(|n| n.error.clone()))
    }
}

fn a_form_stops_the_submit_on_a_missing_or_outside_time() {
    let mut s = Shown::of(FORM);
    s.submit(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    assert_eq!(s.error(0).as_deref(), Some(REQUIRED_TEXT));
    assert_eq!(s.error(1).as_deref(), Some("Pick 09:00 or later."));
    assert_eq!(s.error(2).as_deref(), Some("Pick 17:00 or earlier."));
    s.toggle(0);
    s.choose("hours", 3);
    assert_eq!(s.error(0), None);
    s.toggle(0);
    s.toggle(1);
    s.choose("hours", 9);
    assert_eq!(s.local("b"), Value::str("09:30"));
    assert_eq!(s.error(1), None);
    s.toggle(1);
    s.submit(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    s.toggle(2);
    s.choose("hours", 16);
    s.toggle(2);
    assert_eq!(s.error(2), None);
    s.submit(0);
    assert_eq!(s.local("sent"), Value::Num(1.0));
}

fn a_reset_puts_the_declared_times_back() {
    let mut s = Shown::of(FORM);
    s.toggle(0);
    s.choose("hours", 3);
    s.toggle(0);
    s.toggle(1);
    s.choose("hours", 10);
    s.toggle(1);
    assert_eq!(
        (s.local("a"), s.local("b")),
        (Value::str("03:00"), Value::str("10:30"))
    );
    s.submit(1);
    assert_eq!(
        (s.local("a"), s.local("b")),
        (Value::Null, Value::str("08:30"))
    );
    assert_eq!(
        (s.time(0), s.time(1)),
        ("00:00".to_string(), "08:30".to_string())
    );
    assert_eq!(s.field("A").value(), Some("00:00"));
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "the_picker_shows_the_bound_time",
        the_picker_shows_the_bound_time,
    ),
    (
        "picking_stores_the_time_and_tells_once",
        picking_stores_the_time_and_tells_once,
    ),
    (
        "typing_in_the_field_stores_each_time_it_leaves",
        typing_in_the_field_stores_each_time_it_leaves,
    ),
    (
        "the_picker_follows_the_bound_value",
        the_picker_follows_the_bound_value,
    ),
    (
        "a_field_holding_no_time_shows_midnight_and_stores_nothing",
        a_field_holding_no_time_shows_midnight_and_stores_nothing,
    ),
    (
        "a_twelve_hour_clock_stores_the_same_text",
        a_twelve_hour_clock_stores_the_same_text,
    ),
    (
        "a_new_step_builds_the_picker_again",
        a_new_step_builds_the_picker_again,
    ),
    (
        "a_disabled_picker_takes_nothing",
        a_disabled_picker_takes_nothing,
    ),
    (
        "a_form_stops_the_submit_on_a_missing_or_outside_time",
        a_form_stops_the_submit_on_a_missing_or_outside_time,
    ),
    (
        "a_reset_puts_the_declared_times_back",
        a_reset_puts_the_declared_times_back,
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
