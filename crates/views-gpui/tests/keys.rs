// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for the events of the pointer and the keyboard: `onKey` on the root with
//! its `keys`, `onHover` on a card, a row and a button, and `onFocus` and `onBlur` on the text
//! and number fields, driven as a reader would.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, Focusable, HeadlessAppContext, WindowBounds,
    WindowOptions, assets::AllAssets, px, size, test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, Frame, MemoryStore};

const SRC: &str = r#"<View version="0.1" local={{ keys: [], over: [], seen: [], q: "hi", n: 4, r: null }} onKey={append(local.keys, event)} keys={["ctrl+k", "escape", "?"]}>
  <Card title="Card" onHover={append(local.over, event ? "card in" : "card out")}><Text>Inside</Text></Card>
  <Row onHover={call("save", {}, local.r)}><Text>Row</Text></Row>
  <Button onHover={append(local.over, event ? "button in" : "button out")}>Hover me</Button>
  <TextField bind={local.q} onFocus={append(local.seen, "focus " + event)} onBlur={append(local.seen, "blur " + event)} />
  <NumberInput bind={local.n} onFocus={append(local.seen, "focus " + event)} onBlur={append(local.seen, "blur " + event)} />
  <TextArea bind={local.q} disabled onFocus={append(local.seen, "never")} />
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
        let host = Rc::new(FixtureHost::default().with_result("save", Value::str("saved")));
        let (h, pane) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(720.), px(700.)),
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

    fn window(&mut self, act: impl FnOnce(&mut ui::Window, &mut ui::App)) {
        self.cx
            .update_window(self.h, |_, window, cx| act(window, cx))
            .expect("window");
        self.frames();
    }

    /// Replace the source, as an edit does.
    fn edit(&mut self, src: &str) {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.set_source(src, cx);
            })
        });
        self.frames();
    }

    fn key(&mut self, key: &'static str) {
        self.window(|window, cx| window.press(key, cx));
    }

    fn local(&mut self, field: &str) -> Vec<String> {
        let pane = self.pane.clone();
        let v = self
            .cx
            .update(|cx| pane.read(cx).runtime().get(&["local".into(), field.into()]));
        v.as_list()
            .map(|l| l.iter().map(Value::to_text).collect())
            .unwrap_or_else(|| vec![v.to_text()])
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

    fn hover(&mut self, tag: &str) {
        let (pane, id) = (self.pane.clone(), self.node(tag, 0));
        let eid = self
            .cx
            .update(|cx| pane.read(cx).hover_id(id, &Frame::root()));
        self.window(move |window, cx| window.hover(eid, cx));
    }

    fn focus_view(&mut self) {
        let pane = self.pane.clone();
        self.window(move |window, cx| pane.update(cx, |p, cx| p.focus_view(window, cx)));
    }

    /// Put the focus in the field `tag`, as a press on it does.
    fn focus_field(&mut self, tag: &str) {
        let (pane, id) = (self.pane.clone(), self.node(tag, 0));
        self.window(move |window, cx| {
            let input = pane.read(cx).input(id).expect("input");
            let handle = input.read(cx).focus_handle(cx);
            handle.focus(window, cx);
        });
    }
}

fn listed_keys_run_on_key_with_their_names() {
    let mut s = Shown::of(SRC);
    s.focus_view();
    s.key("ctrl-k");
    s.key("escape");
    s.key("a");
    s.key("ctrl-j");
    s.key("?");
    assert_eq!(s.local("keys"), ["ctrl+k", "escape", "?"]);
    // Shift and `/` as a keyboard sends it: the key `/` with shift held, typing `?`.
    s.key("shift-/->?");
    assert_eq!(s.local("keys"), ["ctrl+k", "escape", "?", "?"]);
    // Plain `/` is not listed.
    s.key("/");
    assert_eq!(s.local("keys").len(), 4);
}

/// A capital in `keys` runs on shift with its letter, not on the letter alone.
fn a_capital_is_shift_with_its_letter() {
    let mut s = Shown::of(CAPS);
    s.focus_view();
    s.key("a");
    s.key("shift-a");
    s.key("A");
    assert_eq!(s.local("keys"), ["shift+a", "shift+a"]);
}

/// Ctrl, Shift and `/` is `"ctrl+?"`, as a view writes it, though the key comes with Ctrl
/// and no typed character; Ctrl and `/` alone is `"ctrl+/"`.
fn ctrl_with_a_shifted_character_is_named_by_what_it_types() {
    let mut s = Shown::of(CHORDS);
    s.focus_view();
    s.key("ctrl-shift-/");
    s.key("ctrl-/");
    s.key("ctrl-?");
    s.key("ctrl-shift-1");
    // A platform that gives the key itself as the typed character does not lose Shift.
    s.key("ctrl-shift-/->/");
    s.key("ctrl-shift-1->1");
    assert_eq!(
        s.local("keys"),
        ["ctrl+?", "ctrl+/", "ctrl+?", "ctrl+!", "ctrl+?", "ctrl+!"]
    );
}

/// Option and AltGr type in a field, so there they are the field's, listed or not; out of a
/// field a listed one runs.
fn option_and_altgr_type_in_a_field() {
    let mut s = Shown::of(TYPES);
    s.focus_field("TextField");
    s.key("alt-/->÷");
    s.key("alt-e->é");
    s.key("ctrl-alt-q->@");
    s.key("ctrl-alt-8->[");
    s.key("ctrl-k");
    assert_eq!(
        s.local("keys"),
        ["ctrl+k"],
        "only the chord reaches the view"
    );
    s.focus_view();
    s.key("alt-/->÷");
    s.key("ctrl-alt-q->@");
    s.key("alt-e->é");
    assert_eq!(s.local("keys"), ["ctrl+k", "alt+/", "ctrl+alt+q"]);
}

const TYPES: &str = r#"<View version="0.1" local={{ keys: [], q: "" }} onKey={append(local.keys, event)} keys={["alt+/", "ctrl+alt+q", "ctrl+k"]}>
  <TextField bind={local.q} />
</View>"#;

/// Alt names the key, not what Option or AltGr makes it type: Option and `/` types `÷` and is
/// `"alt+/"`; AltGr, sent as Ctrl and Alt, and `8` types `[` and is `"ctrl+alt+8"`.
fn alt_is_named_by_the_key_not_what_it_types() {
    let mut s = Shown::of(ALTS);
    s.focus_view();
    s.key("alt-/->÷");
    s.key("alt-?->¿");
    s.key("alt-shift-/->¿");
    s.key("ctrl-alt-8->[");
    s.key("alt-1->¡");
    assert_eq!(
        s.local("keys"),
        ["alt+/", "alt+?", "alt+?", "ctrl+alt+8", "alt+1"]
    );
}

const ALTS: &str = r#"<View version="0.1" local={{ keys: [] }} onKey={append(local.keys, event)} keys={["alt+/", "alt+?", "ctrl+alt+8", "alt+1", "alt+÷"]}>
  <Text>Alts</Text>
</View>"#;

const CHORDS: &str = r#"<View version="0.1" local={{ keys: [] }} onKey={append(local.keys, event)} keys={["ctrl+?", "ctrl+/", "ctrl+!"]}>
  <Text>Chords</Text>
</View>"#;

/// A disabled button runs no `onHover`, as a disabled field runs no `onFocus`.
fn a_disabled_button_runs_no_hover() {
    let mut s = Shown::of(OFF);
    s.hover("Button");
    s.hover("Card");
    assert_eq!(s.local("over"), ["card in"]);
}

const OFF: &str = r#"<View version="0.1" local={{ over: [] }}>
  <Button disabled onHover={append(local.over, event ? "button in" : "button out")}>Off</Button>
  <Card title="Card" onHover={append(local.over, event ? "card in" : "card out")}><Text>Inside</Text></Card>
</View>"#;

const CAPS: &str = r#"<View version="0.1" local={{ keys: [] }} onKey={append(local.keys, event)} keys={["A"]}>
  <Text>Caps</Text>
</View>"#;

fn a_press_on_the_view_gives_it_the_keys() {
    let mut s = Shown::of(SRC);
    s.key("escape");
    assert!(s.local("keys").is_empty(), "nothing has the focus yet");
    let (pane, id) = (s.pane.clone(), s.node("Card", 0));
    let eid = s.cx.update(|cx| pane.read(cx).hover_id(id, &Frame::root()));
    s.window(move |window, cx| window.click(eid, cx));
    s.key("escape");
    assert_eq!(s.local("keys"), ["escape"]);
}

fn a_key_that_types_is_the_fields() {
    let mut s = Shown::of(SRC);
    s.focus_field("TextField");
    s.key("?");
    s.key("ctrl-k");
    let got = s.local("keys");
    assert_eq!(got, ["ctrl+k"], "a chord still reaches the view");
}

/// A focused button takes no typing, so a listed key that types still runs `onKey`; a field
/// beside it, once focused, takes it.
fn a_focused_button_leaves_typing_keys_to_the_view() {
    let mut s = Shown::of(BUTTON);
    s.focus_view();
    s.window(|window, cx| window.focus_next(cx));
    let pane = s.pane.clone();
    let (inside, typing) = s.cx.update(|cx| {
        cx.update_window(s.h, |_, window, cx| {
            let p = pane.read(cx);
            (
                p.child_has_focus(window, cx),
                p.typing_has_focus(window, cx),
            )
        })
        .expect("window")
    });
    assert!(inside, "the button has the focus");
    assert!(!typing, "a button takes no typing");
    s.key("?");
    s.key("a");
    assert_eq!(s.local("keys"), ["?", "a"]);
    s.focus_field("TextField");
    s.key("?");
    s.key("a");
    assert_eq!(s.local("keys"), ["?", "a"], "the field takes them");
}

const BUTTON: &str = r#"<View version="0.1" local={{ keys: [], q: "" }} onKey={append(local.keys, event)} keys={["?", "a"]}>
  <Button>Press</Button>
  <TextField bind={local.q} />
</View>"#;

/// A key `onKey` does not want asks for no new frame; one it runs on does.
fn a_key_that_runs_nothing_draws_nothing() {
    let mut s = Shown::of(SRC);
    s.focus_view();
    let pane = s.pane.clone();
    let asked = Rc::new(std::cell::Cell::new(0));
    let count = asked.clone();
    s.cx.update(|cx| {
        cx.observe(&pane, move |_, _| count.set(count.get() + 1))
            .detach()
    });
    s.key("ctrl-j");
    s.key("b");
    assert_eq!(asked.get(), 0, "keys that ran nothing ask for no frame");
    s.key("escape");
    assert!(asked.get() > 0, "a key that ran asks for one");
    assert_eq!(s.local("keys"), ["escape"]);
}

fn hover_runs_on_the_way_in_and_out() {
    let mut s = Shown::of(SRC);
    s.hover("Card");
    assert_eq!(s.local("over"), ["card in"]);
    // Leaving one and coming over the next arrive in the order they were drawn.
    let sorted = |mut v: Vec<String>| {
        v.sort();
        v
    };
    s.hover("Button");
    let got = s.local("over");
    assert_eq!(got[0], "card in");
    assert_eq!(sorted(got[1..].to_vec()), ["button in", "card out"]);
    s.hover("Card");
    let got = s.local("over");
    assert_eq!(got.len(), 5, "{got:?}");
    assert_eq!(sorted(got[3..].to_vec()), ["button out", "card in"]);
    // The pointer passing over is no press: the row's call does not run.
    s.hover("Row");
    assert_eq!(s.local("r"), [""]);
}

fn fields_say_when_they_take_and_lose_the_focus() {
    let mut s = Shown::of(SRC);
    s.focus_field("TextField");
    assert_eq!(s.local("seen"), ["focus hi"]);
    s.focus_field("NumberInput");
    assert_eq!(s.local("seen"), ["focus hi", "blur hi", "focus 4"]);
    s.focus_view();
    assert_eq!(
        s.local("seen"),
        ["focus hi", "blur hi", "focus 4", "blur 4"]
    );
}

const THREE: &str = r#"<View version="0.1" local={{ seen: [] }}>
  <Button onClick={append(local.seen, "A")}>A</Button>
  <Button onClick={append(local.seen, "B")}>B</Button>
  <Button onClick={append(local.seen, "C")}>C</Button>
</View>"#;

/// Given the focus on the second of three buttons, when an edit takes it out, then the
/// focus is on the button after it; when the last button goes, on the one before it.
fn focus_moves_on_when_its_button_goes() {
    let mut s = Shown::of(THREE);
    s.focus_view();
    for _ in 0..2 {
        s.window(|window, cx| window.focus_next(cx));
    }
    s.key("space");
    assert_eq!(s.local("seen"), ["B"]);
    s.edit(&THREE.replace(
        "  <Button onClick={append(local.seen, \"B\")}>B</Button>\n",
        "",
    ));
    s.key("space");
    assert_eq!(s.local("seen"), ["B", "C"], "C took B's place");
    s.edit(
        &THREE
            .replace(
                "  <Button onClick={append(local.seen, \"B\")}>B</Button>\n",
                "",
            )
            .replace(
                "  <Button onClick={append(local.seen, \"C\")}>C</Button>\n",
                "",
            ),
    );
    s.key("space");
    assert_eq!(
        s.local("seen"),
        ["B", "C", "A"],
        "with nothing after, the one before"
    );
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "listed_keys_run_on_key_with_their_names",
        listed_keys_run_on_key_with_their_names,
    ),
    (
        "a_capital_is_shift_with_its_letter",
        a_capital_is_shift_with_its_letter,
    ),
    (
        "ctrl_with_a_shifted_character_is_named_by_what_it_types",
        ctrl_with_a_shifted_character_is_named_by_what_it_types,
    ),
    (
        "alt_is_named_by_the_key_not_what_it_types",
        alt_is_named_by_the_key_not_what_it_types,
    ),
    (
        "a_disabled_button_runs_no_hover",
        a_disabled_button_runs_no_hover,
    ),
    (
        "a_press_on_the_view_gives_it_the_keys",
        a_press_on_the_view_gives_it_the_keys,
    ),
    (
        "a_key_that_types_is_the_fields",
        a_key_that_types_is_the_fields,
    ),
    (
        "option_and_altgr_type_in_a_field",
        option_and_altgr_type_in_a_field,
    ),
    (
        "a_focused_button_leaves_typing_keys_to_the_view",
        a_focused_button_leaves_typing_keys_to_the_view,
    ),
    (
        "a_key_that_runs_nothing_draws_nothing",
        a_key_that_runs_nothing_draws_nothing,
    ),
    (
        "hover_runs_on_the_way_in_and_out",
        hover_runs_on_the_way_in_and_out,
    ),
    (
        "fields_say_when_they_take_and_lose_the_focus",
        fields_say_when_they_take_and_lose_the_focus,
    ),
    (
        "focus_moves_on_when_its_button_goes",
        focus_moves_on_when_its_button_goes,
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
