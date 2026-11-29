// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for the events that need no press on a button: `onLoad` on the root and
//! `onSubmit` on the text inputs, driven with the keyboard as a reader would.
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
use views_ir::Limits;
use views_runtime::{FixtureHost, MemoryStore};

const SRC: &str = r#"<View version="0.1" local={{ rows: null, loads: 0, q: "", sent: [], note: "", notes: 0, n: 2, sum: 0, off: "" }} onLoad={query("orders", local.rows); set(local.loads, local.loads + 1); notify("Loaded")}>
  <TextField bind={local.q} onSubmit={append(local.sent, event); set(local.q, "")} />
  <TextArea bind={local.note} onSubmit={set(local.notes, local.notes + 1)} />
  <NumberInput bind={local.n} max={50} onSubmit={set(local.sum, local.sum + event)} />
  <TextField bind={local.off} disabled onSubmit={append(local.sent, "never")} />
  <Text>{len(local.rows ?? [])} rows</Text>
</View>"#;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn new() -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let host = FixtureHost::default().with_result(
            "orders",
            Value::list(vec![Value::Num(1.0), Value::Num(2.0)]),
        );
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
                                SRC,
                                Rc::new(host),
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

    /// Put the caret in the `nth` field of this tag and replace what it holds, as typing does.
    fn write(&mut self, tag: &'static str, nth: usize, text: &'static str) {
        let pane = self.pane.clone();
        self.window(move |window, cx| {
            let p = pane.read(cx);
            let doc = p.runtime().doc();
            let id = doc
                .preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == tag)
                .nth(nth)
                .expect("node");
            if tag == "TextArea" {
                let area = p.text_area(id).expect("area");
                area.update(cx, |s, cx| {
                    s.focus(window, cx);
                    s.set_value(text, window, cx);
                    cx.emit(InputEvent::Change);
                });
            } else {
                let input = p.input(id).expect("input");
                input.update(cx, |s, cx| {
                    s.focus(window, cx);
                    s.set_value(text, window, cx);
                    cx.emit(InputEvent::Change);
                });
            }
        });
    }
}

fn nums(v: &Value) -> Vec<String> {
    v.as_list()
        .map(|l| l.iter().map(Value::to_text).collect())
        .unwrap_or_default()
}

fn the_view_loads_once_and_says_so() {
    let mut s = Shown::new();
    assert_eq!(s.local("loads"), Value::Num(1.0));
    assert_eq!(s.local("rows").as_list().map(<[Value]>::len), Some(2));
    let pane = s.pane.clone();
    assert_eq!(s.cx.update(|cx| pane.read(cx).overlay_counts()), (1, 0));
    // More frames and an edit do not load again.
    s.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            let edited = SRC.replace("rows</Text>", "orders</Text>");
            p.set_source(&edited, cx);
        })
    });
    s.frames();
    assert_eq!(s.local("loads"), Value::Num(1.0));
    assert_eq!(s.cx.update(|cx| pane.read(cx).overlay_counts()), (1, 0));
}

fn enter_in_a_field_submits_what_it_holds() {
    let mut s = Shown::new();
    s.write("TextField", 0, "first");
    assert!(nums(&s.local("sent")).is_empty());
    s.key("enter");
    assert_eq!(nums(&s.local("sent")), ["first"]);
    // The action emptied the bound value, and the field followed.
    assert_eq!(s.local("q"), Value::str(""));
    s.write("TextField", 0, "second");
    s.key("enter");
    assert_eq!(nums(&s.local("sent")), ["first", "second"]);
}

fn a_text_area_submits_on_the_secondary_enter_only() {
    let mut s = Shown::new();
    s.write("TextArea", 0, "one");
    s.key("enter");
    assert_eq!(s.local("notes"), Value::Num(0.0));
    let held = s.local("note").to_text();
    assert!(held.starts_with("one"), "{held:?}");
    let secondary = s.cx.update(|cx| {
        if cx.platform_info().is_mac() {
            "cmd-enter"
        } else {
            "ctrl-enter"
        }
    });
    s.key(secondary);
    assert_eq!(s.local("notes"), Value::Num(1.0));
    assert_eq!(s.local("note").to_text(), held);
}

fn a_number_submits_its_value_within_its_bounds() {
    let mut s = Shown::new();
    s.write("NumberInput", 0, "7");
    s.key("enter");
    assert_eq!(s.local("sum"), Value::Num(7.0));
    s.write("NumberInput", 0, "900");
    s.key("enter");
    assert_eq!(
        (s.local("n"), s.local("sum")),
        (Value::Num(50.0), Value::Num(57.0))
    );
}

fn a_disabled_field_submits_nothing() {
    let mut s = Shown::new();
    s.write("TextField", 1, "x");
    s.key("enter");
    assert!(nums(&s.local("sent")).is_empty());
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "the_view_loads_once_and_says_so",
        the_view_loads_once_and_says_so,
    ),
    (
        "enter_in_a_field_submits_what_it_holds",
        enter_in_a_field_submits_what_it_holds,
    ),
    (
        "a_text_area_submits_on_the_secondary_enter_only",
        a_text_area_submits_on_the_secondary_enter_only,
    ),
    (
        "a_number_submits_its_value_within_its_bounds",
        a_number_submits_its_value_within_its_bounds,
    ),
    (
        "a_disabled_field_submits_nothing",
        a_disabled_field_submits_nothing,
    ),
];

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
