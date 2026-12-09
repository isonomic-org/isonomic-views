// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for `ColorPicker` and `CodeInput`: a swatch stores the name of its
//! palette color, typed digits fill a code and `onComplete` runs on the last one, `disabled`
//! takes nothing, a value set from outside shows, and both take part in a `Form`.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets, component::input::OtpState, px, size, test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, Frame, MemoryStore, REQUIRED_TEXT};

const SRC: &str = r##"<View version="0.1" local={{ color: "blue", few: null, off: "red", n: 0, last: null, code: "", pin: "12", done: 0, got: null }}>
  <ColorPicker bind={local.color} label="Color" onChange={set(local.n, local.n + 1); set(local.last, event)} />
  <ColorPicker bind={local.few} label="Few" colors={["chart-2", "#00ff00", "cyan"]} />
  <ColorPicker bind={local.off} label="Off" colors={["red", "green"]} disabled onChange={set(local.n, local.n + 1)} />
  <CodeInput bind={local.code} label="Code" length={4} onChange={set(local.n, local.n + 1)} onComplete={set(local.done, local.done + 1); set(local.got, event)} />
  <CodeInput bind={local.pin} label="PIN" length={4} masked disabled />
</View>"##;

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
        s.cx.update_window(s.h, |_, window, _| window.activate_window())
            .expect("window");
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

    fn set(&mut self, field: &str, v: Value) {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.runtime()
                    .set(&["local".into(), field.into()], v)
                    .expect("set");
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

    fn shown(&mut self, tag: &str, nth: usize) -> String {
        let (pane, id) = (self.pane.clone(), self.node(tag, nth));
        self.cx
            .update(|cx| pane.read(cx).shown(id).unwrap_or_default().to_string())
    }

    fn swatch(&mut self, nth: usize, name: &str) -> ui::ElementId {
        let (pane, id) = (self.pane.clone(), self.node("ColorPicker", nth));
        self.cx
            .update(|cx| pane.read(cx).swatch_id(id, &Frame::root(), name))
    }

    /// Whether the `nth` picker offers a swatch of the palette color `name`.
    fn offers(&mut self, nth: usize, name: &str) -> bool {
        let id = self.swatch(nth, name);
        self.window(|window, _| window.try_find(id).is_some())
    }

    /// Click the swatch of the palette color `name` in the `nth` picker.
    fn pick(&mut self, nth: usize, name: &str) {
        let id = self.swatch(nth, name);
        self.window(|window, cx| window.click(id, cx));
    }

    fn code(&mut self, nth: usize) -> Entity<OtpState> {
        let (pane, id) = (self.pane.clone(), self.node("CodeInput", nth));
        self.cx.update(|cx| pane.read(cx).code(id).expect("code"))
    }

    fn digits(&mut self, nth: usize) -> String {
        let code = self.code(nth);
        self.cx.update(|cx| code.read(cx).value().to_string())
    }

    /// Put the caret in the `nth` code and press each key of `keys`.
    fn type_code(&mut self, nth: usize, keys: &[&'static str]) {
        let code = self.code(nth);
        self.window(move |window, cx| code.update(cx, |s, cx| s.focus(window, cx)));
        for key in keys {
            self.window(|window, cx| window.press(key, cx));
        }
    }
}

fn a_swatch_stores_the_name_of_its_color() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown("ColorPicker", 0), "blue");
    // With no list, the picker offers the default palette colors.
    for name in views_catalog::PICKER_COLORS {
        assert!(s.offers(0, name), "{name}");
    }
    assert!(!s.offers(0, "chart-1"));
    s.pick(0, "green");
    assert_eq!(s.local("color"), Value::str("green"));
    assert_eq!(
        (s.local("n"), s.local("last")),
        (Value::Num(1.0), Value::str("green"))
    );
    assert_eq!(s.shown("ColorPicker", 0), "green");
    // Picking the color that is picked changes nothing.
    s.pick(0, "green");
    assert_eq!(s.local("n"), Value::Num(1.0));
    s.pick(0, "gray");
    assert_eq!(s.local("color"), Value::str("gray"));
}

fn a_list_offers_only_palette_names() {
    let mut s = Shown::of(SRC);
    // The second picker offers chart-2 and cyan; the raw color is left out.
    assert!(s.offers(1, "chart-2") && s.offers(1, "cyan"));
    assert!(!s.offers(1, "#00ff00") && !s.offers(1, "blue"));
    assert_eq!(s.shown("ColorPicker", 1), "");
    s.pick(1, "chart-2");
    assert_eq!(s.local("few"), Value::str("chart-2"));
    assert_eq!(s.shown("ColorPicker", 1), "chart-2");
    // A value that is no offered color shows none picked.
    s.set("few", Value::str("#123456"));
    assert_eq!(s.shown("ColorPicker", 1), "");
    s.set("few", Value::str("blue"));
    assert_eq!(s.shown("ColorPicker", 1), "");
}

fn a_disabled_picker_takes_nothing() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown("ColorPicker", 2), "red");
    assert!(s.offers(2, "green"));
    s.pick(2, "green");
    assert_eq!(s.local("off"), Value::str("red"));
    assert_eq!(s.local("n"), Value::Num(0.0));
}

fn typed_digits_fill_the_code_and_the_last_completes_it() {
    let mut s = Shown::of(SRC);
    s.type_code(0, &["0", "4", "x", "2"]);
    assert_eq!(s.local("code"), Value::str("042"));
    assert_eq!(s.local("n"), Value::Num(3.0), "a letter is not typed");
    assert_eq!(s.local("done"), Value::Num(0.0));
    s.type_code(0, &["9"]);
    assert_eq!(s.local("code"), Value::str("0429"));
    assert_eq!(
        (s.local("done"), s.local("got")),
        (Value::Num(1.0), Value::str("0429"))
    );
    // A full code takes no more digits; Backspace takes the last one out.
    s.type_code(0, &["7"]);
    assert_eq!(s.local("code"), Value::str("0429"));
    s.type_code(0, &["backspace", "backspace"]);
    assert_eq!(s.local("code"), Value::str("04"));
    assert_eq!(s.shown("CodeInput", 0), "04");
    assert_eq!(s.local("done"), Value::Num(1.0));
}

fn a_code_set_from_outside_shows_and_a_masked_one_hides() {
    let mut s = Shown::of(SRC);
    s.set("code", Value::str("98"));
    assert_eq!(s.digits(0), "98");
    // More than the length, or letters, shows the leading digits only.
    s.set("code", Value::str("123456"));
    assert_eq!(s.digits(0), "1234");
    s.set("code", Value::str("7a8"));
    assert_eq!(s.digits(0), "7");
    assert_eq!(s.shown("CodeInput", 1), "••");
    let pin = s.code(1);
    assert!(s.cx.update(|cx| pin.read(cx).is_masked()));
    s.type_code(1, &["3"]);
    assert_eq!(
        s.local("pin"),
        Value::str("12"),
        "a disabled code takes nothing"
    );
}

fn a_new_length_gives_new_boxes() {
    const LEN: &str = r#"<View version="0.1" local={{ code: "123", n: 4 }}>
  <CodeInput bind={local.code} length={local.n} />
</View>"#;
    let mut s = Shown::of(LEN);
    let len = |s: &mut Shown| {
        let code = s.code(0);
        s.cx.update(|cx| code.read(cx).len())
    };
    assert_eq!(len(&mut s), 4);
    s.set("n", Value::Num(6.0));
    assert_eq!(len(&mut s), 6);
    assert_eq!(s.digits(0), "123");
    s.set("n", Value::Num(2.0));
    assert_eq!((len(&mut s), s.digits(0)), (2, "12".to_string()));
}

const FORM: &str = r#"<View version="0.1" local={{ code: "12", color: null, sent: 0 }}>
  <Form onSubmit={set(local.sent, local.sent + 1)}>
    <CodeInput bind={local.code} label="Code" length={4} />
    <ColorPicker bind={local.color} label="Color" required />
    <Button type="submit">Save</Button>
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

    fn error(&mut self, tag: &str, nth: usize) -> Option<String> {
        let (pane, id) = (self.pane.clone(), self.node(tag, nth));
        self.cx
            .update(|cx| pane.read(cx).field(id).and_then(|n| n.error.clone()))
    }
}

fn a_form_waits_for_the_whole_code_and_a_color() {
    let mut s = Shown::of(FORM);
    assert_eq!(
        s.error("CodeInput", 0),
        None,
        "nothing is said before a submit"
    );
    s.press_button(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    assert_eq!(
        s.error("CodeInput", 0).as_deref(),
        Some("Enter all 4 digits.")
    );
    assert_eq!(s.error("ColorPicker", 0).as_deref(), Some(REQUIRED_TEXT));
    // A bound code with a letter shows the digits before it, and the form says why it waits.
    s.set("code", Value::str("12a4"));
    assert_eq!(s.digits(0), "12");
    assert_eq!(s.error("CodeInput", 0).as_deref(), Some("Use digits only."));
    s.set("code", Value::str("12"));
    s.type_code(0, &["3", "4"]);
    assert_eq!(s.error("CodeInput", 0), None);
    s.pick(0, "red");
    assert_eq!(s.error("ColorPicker", 0), None);
    s.press_button(0);
    assert_eq!(s.local("sent"), Value::Num(1.0));
    // A reset puts the declared code and no color back.
    s.press_button(1);
    assert_eq!(
        (s.local("code"), s.local("color")),
        (Value::str("12"), Value::Null)
    );
    assert_eq!(s.digits(0), "12");
    assert_eq!(s.shown("ColorPicker", 0), "");
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "a_swatch_stores_the_name_of_its_color",
        a_swatch_stores_the_name_of_its_color,
    ),
    (
        "a_list_offers_only_palette_names",
        a_list_offers_only_palette_names,
    ),
    (
        "a_disabled_picker_takes_nothing",
        a_disabled_picker_takes_nothing,
    ),
    (
        "typed_digits_fill_the_code_and_the_last_completes_it",
        typed_digits_fill_the_code_and_the_last_completes_it,
    ),
    (
        "a_code_set_from_outside_shows_and_a_masked_one_hides",
        a_code_set_from_outside_shows_and_a_masked_one_hides,
    ),
    ("a_new_length_gives_new_boxes", a_new_length_gives_new_boxes),
    (
        "a_form_waits_for_the_whole_code_and_a_color",
        a_form_waits_for_the_whole_code_and_a_color,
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
