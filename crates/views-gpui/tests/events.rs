// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for fields and for the events that need no press on a button: `onLoad` on
//! the root, `onSubmit` on the text inputs and `Timer`, driven with the keyboard as a reader would.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, EntityInputHandler, HeadlessAppContext,
    WindowBounds, WindowOptions, assets::AllAssets, component::input::InputEvent, px, size,
    test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::Limits;
use views_runtime::{FixtureHost, MemoryStore};

const SRC: &str = r#"<View version="0.1" local={{ rows: null, loads: 0, q: "", sent: [], note: "", notes: 0, n: 2, sum: 0, off: "", timing: false, ticks: 0, name: "", tried: false }} onLoad={query("orders", local.rows); set(local.loads, local.loads + 1); notify("Loaded")}>
  <TextField bind={local.q} onSubmit={append(local.sent, event); set(local.q, "")} />
  <TextArea bind={local.note} onSubmit={set(local.notes, local.notes + 1)} />
  <NumberInput bind={local.n} max={50} onSubmit={set(local.sum, local.sum + event)} />
  <TextField bind={local.off} disabled onSubmit={append(local.sent, "never")} />
  <Text>{len(local.rows ?? [])} rows</Text>
  <TextField bind={local.name} label="Name" required description="Shown to others." error={local.tried && local.name == "" ? "Enter a name." : null} />
  <Checkbox bind={local.timing} label="Time it" />
  <If when={local.timing}><Timer every={2} onTick={set(local.ticks, event)} /></If>
  <Text>{formatTime(now(), "HH:mm:ss")}</Text>
</View>"#;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
    host: Rc<FixtureHost>,
}

impl Shown {
    fn new() -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        // 2026-11-14 09:41:30 in UTC.
        let host = Rc::new(
            FixtureHost::default()
                .with_time(1_794_649_290.0, 0)
                .with_result(
                    "orders",
                    Value::list(vec![Value::Num(1.0), Value::Num(2.0)]),
                ),
        );
        let pane_host = host.clone();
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
                                pane_host,
                                MemoryStore::handle(),
                                Limits::default(),
                            )
                        })
                    },
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane, host };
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

/// Enter while an input method composes only commits the composition; the next Enter submits.
fn enter_while_composing_commits_and_submits_nothing() {
    let mut s = Shown::new();
    s.write("TextField", 0, "ka");
    let pane = s.pane.clone();
    s.window(move |window, cx| {
        let p = pane.read(cx);
        let doc = p.runtime().doc();
        let id = doc
            .preorder()
            .into_iter()
            .find(|id| doc.nodes[id].tag == "TextField")
            .expect("field");
        let input = p.input(id).expect("input");
        input.update(cx, |i, cx| {
            i.replace_and_mark_text_in_range(None, "\u{304b}", None, window, cx);
        });
    });
    s.key("enter");
    assert!(nums(&s.local("sent")).is_empty(), "composing");
    s.key("enter");
    assert_eq!(nums(&s.local("sent")).len(), 1, "after the composition");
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

fn a_timer_follows_the_hosts_clock_while_it_is_shown() {
    let mut s = Shown::new();
    let pane = s.pane.clone();
    let clock = |s: &mut Shown| {
        let pane = pane.clone();
        s.cx.update(|cx| {
            let p = pane.read(cx);
            let texts: Vec<_> = {
                let doc = p.runtime().doc();
                doc.preorder()
                    .into_iter()
                    .filter(|id| doc.nodes[id].tag == "Text")
                    .collect()
            };
            p.shown(texts[1]).unwrap_or_default().to_string()
        })
    };
    let timers = |s: &mut Shown| {
        let pane = pane.clone();
        s.cx.update(|cx| pane.read(cx).timers())
    };
    assert_eq!((clock(&mut s), timers(&mut s)), ("09:41:30".to_string(), 0));
    // Time passes while the timer is hidden: the clock follows, nothing ticks.
    s.host.advance(60.0);
    s.cx.update(|cx| pane.update(cx, |_, cx| cx.notify()));
    s.frames();
    assert_eq!(clock(&mut s), "09:42:30");
    assert_eq!(s.local("ticks"), Value::Num(0.0));
    s.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            let path = ["local".to_string(), "timing".to_string()];
            p.runtime().set(&path, Value::Bool(true)).expect("set");
            cx.notify();
        })
    });
    s.frames();
    assert_eq!(timers(&mut s), 1);
    s.host.advance(1.0);
    s.cx.update(|cx| pane.update(cx, |_, cx| cx.notify()));
    s.frames();
    assert_eq!(s.local("ticks"), Value::Num(0.0));
    s.host.advance(1.5);
    s.cx.update(|cx| pane.update(cx, |_, cx| cx.notify()));
    s.frames();
    assert_eq!(s.local("ticks"), Value::Num(1.0));
    assert_eq!(clock(&mut s), "09:42:32");
}

fn a_field_shows_its_help_until_the_view_reports_an_error() {
    let mut s = Shown::new();
    let pane = s.pane.clone();
    let note = |s: &mut Shown| {
        let pane = pane.clone();
        s.cx.update(|cx| {
            let p = pane.read(cx);
            let doc = p.runtime().doc();
            let field = doc
                .preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == "TextField")
                .nth(2)
                .expect("field");
            p.field(field).cloned().expect("note")
        })
    };
    let set = |s: &mut Shown, field: &str, v: Value| {
        let pane = pane.clone();
        let path = ["local".to_string(), field.to_string()];
        s.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.runtime().set(&path, v).expect("set");
                cx.notify();
            })
        });
        s.frames();
    };
    let first = note(&mut s);
    assert!(first.required && first.error.is_none());
    assert_eq!(first.description.as_deref(), Some("Shown to others."));
    set(&mut s, "tried", Value::Bool(true));
    assert_eq!(note(&mut s).error.as_deref(), Some("Enter a name."));
    set(&mut s, "name", Value::str("Ada"));
    assert_eq!(note(&mut s).error, None);
    // A field with none of the three has nothing around it.
    let plain = s.cx.update(|cx| {
        let p = pane.read(cx);
        p.field(p.find("TextField").expect("field")).cloned()
    });
    assert_eq!(plain, None);
}

fn a_number_field_keeps_a_minus_sign_while_it_is_typed() {
    let mut s = Shown::new();
    s.write("NumberInput", 0, "-");
    let pane = s.pane.clone();
    let text = |s: &mut Shown| {
        let pane = pane.clone();
        s.cx.update(|cx| {
            let p = pane.read(cx);
            let input = p.input(p.find("NumberInput").expect("n")).expect("input");
            input.read(cx).value().to_string()
        })
    };
    assert_eq!(text(&mut s), "-");
    assert_eq!(s.local("n"), Value::Num(2.0));
    s.write("NumberInput", 0, "-4");
    assert_eq!(
        (text(&mut s), s.local("n")),
        ("-4".to_string(), Value::Num(-4.0))
    );
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "a_field_shows_its_help_until_the_view_reports_an_error",
        a_field_shows_its_help_until_the_view_reports_an_error,
    ),
    (
        "a_number_field_keeps_a_minus_sign_while_it_is_typed",
        a_number_field_keeps_a_minus_sign_while_it_is_typed,
    ),
    (
        "a_timer_follows_the_hosts_clock_while_it_is_shown",
        a_timer_follows_the_hosts_clock_while_it_is_shown,
    ),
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
    (
        "enter_while_composing_commits_and_submits_nothing",
        enter_while_composing_commits_and_submits_nothing,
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
