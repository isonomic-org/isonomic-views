// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for Enter in a `NumberInput` that holds no number: in a form it stores
//! null and lets the form decide; with its own `onSubmit`, outside a form, or in a disabled
//! field, nothing runs.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets, component::input::InputEvent, px, size, test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::{Limits, NodeId};
use views_runtime::{DenyAll, MemoryStore, REQUIRED_TEXT};

/// A form with a required number field and one that is not.
const FORM: &str = r#"<View version="0.1" local={{ seats: 3, age: 40, sent: 0, changes: 0 }}>
  <Form onSubmit={set(local.sent, local.sent + 1)}>
    <NumberInput bind={local.seats} label="Seats" required />
    <NumberInput bind={local.age} label="Age" onChange={set(local.changes, local.changes + 1)} />
  </Form>
</View>"#;

/// A number field with its own `onSubmit` in a form, and one outside any form.
const OWN: &str = r#"<View version="0.1" local={{ n: 5, m: 6, sent: 0, own: 0, changes: 0 }}>
  <Form onSubmit={set(local.sent, local.sent + 1)}>
    <NumberInput bind={local.n} onSubmit={set(local.own, local.own + 1)} onChange={set(local.changes, local.changes + 1)} />
  </Form>
  <NumberInput bind={local.m} onChange={set(local.changes, local.changes + 1)} />
</View>"#;

/// A disabled number field in a form, one empty and one holding a number.
const OFF: &str = r#"<View version="0.1" local={{ a: null, b: 2, sent: 0, changes: 0 }}>
  <Form onSubmit={set(local.sent, local.sent + 1)}>
    <NumberInput bind={local.a} disabled onChange={set(local.changes, local.changes + 1)} />
    <NumberInput bind={local.b} disabled onChange={set(local.changes, local.changes + 1)} />
  </Form>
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
        let (h, pane) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(720.), px(600.)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| {
                        cx.new(|_| {
                            ViewPane::with_host(
                                src,
                                Rc::new(DenyAll),
                                MemoryStore::handle(),
                                Limits::default(),
                            )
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

    fn window(&mut self, act: impl FnOnce(&mut ui::Window, &mut ui::App)) {
        self.cx
            .update_window(self.h, |_, window, cx| act(window, cx))
            .expect("window");
        self.frames();
    }

    fn key(&mut self, key: &'static str) {
        self.window(|window, cx| window.press(key, cx));
    }

    fn local(&mut self, field: &str) -> Value {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).runtime().get(&["local".into(), field.into()]))
    }

    fn node(&mut self, nth: usize) -> NodeId {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let doc = pane.read(cx).runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == "NumberInput")
                .nth(nth)
                .expect("node")
        })
    }

    /// Put the caret in the `nth` number field and replace what it holds, as typing does.
    fn write(&mut self, nth: usize, text: &'static str) {
        let (pane, id) = (self.pane.clone(), self.node(nth));
        self.window(move |window, cx| {
            let input = pane.read(cx).input(id).expect("input");
            input.update(cx, |s, cx| {
                s.focus(window, cx);
                s.set_value(text, window, cx);
                cx.emit(InputEvent::Change);
            });
        });
    }

    /// Type `text` in the `nth` number field and press Enter.
    fn enter(&mut self, nth: usize, text: &'static str) {
        self.write(nth, text);
        self.key("enter");
    }

    /// The error under the `nth` number field.
    fn error(&mut self, nth: usize) -> Option<String> {
        let (pane, id) = (self.pane.clone(), self.node(nth));
        self.cx
            .update(|cx| pane.read(cx).field(id).and_then(|n| n.error.clone()))
    }
}

fn enter_in_an_empty_required_number_field_stops_the_submit() {
    let mut s = Shown::of(FORM);
    s.enter(0, "");
    assert_eq!(s.local("sent"), Value::Num(0.0));
    assert_eq!(s.local("seats"), Value::Null);
    assert_eq!(s.error(0).as_deref(), Some(REQUIRED_TEXT));
    // A number takes the error away, and Enter then submits.
    s.enter(0, "4");
    assert_eq!(s.error(0), None);
    assert_eq!(
        (s.local("sent"), s.local("seats")),
        (Value::Num(1.0), Value::Num(4.0))
    );
}

fn enter_on_text_that_is_not_a_number_stores_null_and_submits() {
    // The field takes no letters; a sign or a point alone is text that is not a number.
    for text in ["-", ".", "-."] {
        let mut s = Shown::of(FORM);
        s.enter(1, text);
        assert_eq!(s.local("age"), Value::Null, "{text}");
        assert_eq!(s.local("changes"), Value::Num(1.0), "{text}");
        assert_eq!(s.local("sent"), Value::Num(1.0), "{text}");
        assert_eq!(s.error(1), None, "{text}");
        // Null already: Enter again submits but changes nothing.
        s.key("enter");
        assert_eq!(s.local("changes"), Value::Num(1.0), "{text}");
        assert_eq!(s.local("sent"), Value::Num(2.0), "{text}");
    }
}

fn enter_without_a_number_runs_nothing_in_a_field_with_its_own_submit() {
    let mut s = Shown::of(OWN);
    s.enter(0, "");
    assert_eq!(
        (s.local("n"), s.local("own"), s.local("sent")),
        (Value::Num(5.0), Value::Num(0.0), Value::Num(0.0))
    );
    assert_eq!(s.local("changes"), Value::Num(0.0));
    // With a number it stores it and runs its own onSubmit, not the form's.
    s.enter(0, "7");
    assert_eq!(
        (s.local("n"), s.local("own"), s.local("sent")),
        (Value::Num(7.0), Value::Num(1.0), Value::Num(0.0))
    );
}

fn enter_without_a_number_outside_a_form_changes_nothing() {
    let mut s = Shown::of(OWN);
    s.enter(1, "");
    assert_eq!(s.local("m"), Value::Num(6.0));
    s.enter(1, "-");
    assert_eq!(s.local("m"), Value::Num(6.0));
    assert_eq!(
        (s.local("changes"), s.local("sent")),
        (Value::Num(0.0), Value::Num(0.0))
    );
}

fn enter_in_a_disabled_number_field_stores_nothing_and_does_not_submit() {
    for (nth, text) in [(0, ""), (0, "-"), (1, ""), (1, ".")] {
        let mut s = Shown::of(OFF);
        s.enter(nth, text);
        // Enter reaches the field even when the keyboard cannot.
        let (pane, id) = (s.pane.clone(), s.node(nth));
        s.window(move |_, cx| {
            let input = pane.read(cx).input(id).expect("input");
            input.update(cx, |_, cx| {
                cx.emit(InputEvent::PressEnter {
                    secondary: false,
                    shift: false,
                })
            });
        });
        assert_eq!(s.local("a"), Value::Null, "{nth} {text}");
        assert_eq!(s.local("b"), Value::Num(2.0), "{nth} {text}");
        assert_eq!(
            (s.local("sent"), s.local("changes")),
            (Value::Num(0.0), Value::Num(0.0)),
            "{nth} {text}"
        );
        assert_eq!(s.error(nth), None, "{nth} {text}");
    }
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "enter_in_an_empty_required_number_field_stops_the_submit",
        enter_in_an_empty_required_number_field_stops_the_submit,
    ),
    (
        "enter_on_text_that_is_not_a_number_stores_null_and_submits",
        enter_on_text_that_is_not_a_number_stores_null_and_submits,
    ),
    (
        "enter_without_a_number_runs_nothing_in_a_field_with_its_own_submit",
        enter_without_a_number_runs_nothing_in_a_field_with_its_own_submit,
    ),
    (
        "enter_without_a_number_outside_a_form_changes_nothing",
        enter_without_a_number_outside_a_form_changes_nothing,
    ),
    (
        "enter_in_a_disabled_number_field_stores_nothing_and_does_not_submit",
        enter_in_a_disabled_number_field_stores_nothing_and_does_not_submit,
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
