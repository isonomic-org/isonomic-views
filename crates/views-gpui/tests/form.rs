// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for `Form`: its buttons, Enter in its fields, and what a stopped submit
//! shows.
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
use views_runtime::{
    DenyAll, FixtureHost, Host, MAX_FORM_FIELDS, MemoryStore, REQUIRED_TEXT, TOO_MANY_FIELDS_TEXT,
};

const SRC: &str = r#"<View version="0.1" local={{ name: "", seats: 3, code: "", mail: "", ok: false, sent: 0, codes: 0, cleared: 0, out: 0 }}>
  <Form onSubmit={set(local.sent, local.sent + 1)} onReset={set(local.cleared, local.cleared + 1)}>
    <TextField bind={local.name} label="Name" required description="Shown to others." />
    <NumberInput bind={local.seats} label="Seats" />
    <TextField bind={local.code} onSubmit={set(local.codes, local.codes + 1)} />
    <TextField bind={local.mail} type="email" maxLength={12} label="Email" />
    <Checkbox bind={local.ok} label="I agree" required disabled={local.seats == 9} />
    <Row>
      <Button type="submit">Create</Button>
      <Button type="reset">Start over</Button>
    </Row>
  </Form>
  <Button type="submit" onClick={set(local.out, local.out + 1)}>Outside</Button>
</View>"#;

/// A form with one surface of its own in it (`{surface}`), which holds a required field.
const SURFACE: &str = r#"<View version="0.1" local={{ a: "", b: "", open: false, sent: 0, inner: 0 }}>
  <Form onSubmit={set(local.sent, local.sent + 1)}>
    <TextField bind={local.a} label="Outer" required />
    {surface}
      <TextField bind={local.b} label="Inner" required />
      <Button type="submit" onClick={set(local.inner, local.inner + 1)}>Inner</Button>
    {end}
    <Button type="submit">Send</Button>
  </Form>
</View>"#;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn new() -> Self {
        Self::with(SRC.to_string(), Rc::new(DenyAll))
    }

    fn with(src: String, host: Rc<dyn Host>) -> Self {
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

    fn node(&mut self, tag: &'static str, nth: usize) -> NodeId {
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

    /// Press the `nth` button as the reader does.
    fn press(&mut self, nth: usize) {
        let (pane, id) = (self.pane.clone(), self.node("Button", nth));
        self.cx
            .update(|cx| pane.update(cx, |p, cx| p.press(id, cx)));
        self.frames();
    }

    /// Put the caret in the `nth` field of this tag and replace what it holds, as typing does.
    fn write(&mut self, tag: &'static str, nth: usize, text: &'static str) {
        let (pane, id) = (self.pane.clone(), self.node(tag, nth));
        self.window(move |window, cx| {
            let input = pane.read(cx).input(id).expect("input");
            input.update(cx, |s, cx| {
                s.focus(window, cx);
                s.set_value(text, window, cx);
                cx.emit(InputEvent::Change);
            });
        });
    }

    /// Tick the box the form requires, as a press on it does.
    fn tick(&mut self) {
        self.turn_on("ok");
    }

    /// Set a flag in local state, as an action of the view does.
    fn turn_on(&mut self, field: &'static str) {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.runtime()
                    .set(&["local".into(), field.into()], Value::Bool(true))
                    .expect("set");
                cx.notify();
            })
        });
        self.frames();
    }

    /// What the required box shows: its mark and its error.
    fn agree(&mut self) -> (bool, Option<String>) {
        let (pane, id) = (self.pane.clone(), self.node("Checkbox", 0));
        self.cx.update(|cx| {
            let note = pane.read(cx).field(id).cloned().unwrap_or_default();
            (note.required, note.error)
        })
    }

    /// The error under the `nth` text field, and the text the field holds.
    fn field(&mut self, nth: usize) -> (Option<String>, String) {
        let (pane, id) = (self.pane.clone(), self.node("TextField", nth));
        self.cx.update(|cx| {
            let p = pane.read(cx);
            let error = p.field(id).and_then(|n| n.error.clone());
            let held = p.input(id).expect("input").read(cx).value().to_string();
            (error, held)
        })
    }
}

fn a_submit_button_is_stopped_until_the_required_field_is_filled() {
    let mut s = Shown::new();
    s.tick();
    assert_eq!(s.field(0).0, None);
    s.press(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    assert_eq!(s.field(0).0.as_deref(), Some(REQUIRED_TEXT));
    // Typing takes the error away at once; the next submit goes through.
    s.write("TextField", 0, "Ada");
    assert_eq!(s.field(0).0, None);
    s.press(0);
    assert_eq!(s.local("sent"), Value::Num(1.0));
}

fn enter_in_a_field_submits_the_form_around_it() {
    let mut s = Shown::new();
    s.tick();
    s.write("NumberInput", 0, "5");
    s.key("enter");
    assert_eq!(s.local("sent"), Value::Num(0.0));
    assert_eq!(s.field(0).0.as_deref(), Some(REQUIRED_TEXT));
    s.write("TextField", 0, "Ada");
    s.key("enter");
    assert_eq!(
        (s.local("sent"), s.local("seats")),
        (Value::Num(1.0), Value::Num(5.0))
    );
    // A field with its own onSubmit runs that and leaves the form alone.
    s.write("TextField", 1, "x1");
    s.key("enter");
    assert_eq!(
        (s.local("codes"), s.local("sent")),
        (Value::Num(1.0), Value::Num(1.0))
    );
}

fn a_reset_button_puts_the_fields_back() {
    let mut s = Shown::new();
    s.press(0);
    s.write("TextField", 1, "x1");
    s.write("NumberInput", 0, "9");
    s.press(1);
    assert_eq!(
        (s.local("code"), s.local("seats"), s.local("cleared")),
        (Value::str(""), Value::Num(3.0), Value::Num(1.0))
    );
    // The fields follow, and the stopped submit is forgotten.
    assert_eq!(s.field(1), (None, String::new()));
    assert_eq!(s.field(0).0, None);
}

fn a_submit_button_outside_a_form_only_runs_its_own_actions() {
    let mut s = Shown::new();
    s.press(2);
    assert_eq!(
        (s.local("out"), s.local("sent")),
        (Value::Num(1.0), Value::Num(0.0))
    );
    assert_eq!(s.field(0).0, None);
}

fn broken_rules_show_their_own_lines_after_a_stopped_submit() {
    let mut s = Shown::new();
    s.write("TextField", 0, "Ada");
    s.write("TextField", 2, "ada");
    // Nothing is said before the first try.
    assert_eq!(s.field(2).0, None);
    assert_eq!(s.agree(), (true, None));
    s.press(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    assert_eq!(s.field(2).0.as_deref(), Some("Enter an email address."));
    assert_eq!(s.agree(), (true, Some(REQUIRED_TEXT.to_string())));
    // Each line goes as soon as its field is right, and another rule takes its place.
    s.write("TextField", 2, "ada@example.com");
    assert_eq!(s.field(2).0.as_deref(), Some("Use at most 12 characters."));
    s.write("TextField", 2, "a@example.io");
    assert_eq!(s.field(2).0, None);
    s.tick();
    assert_eq!(s.agree(), (true, None));
    s.press(0);
    assert_eq!(s.local("sent"), Value::Num(1.0));
}

fn a_disabled_field_neither_stops_the_submit_nor_shows_a_line() {
    let mut s = Shown::new();
    s.write("TextField", 0, "Ada");
    s.press(0);
    assert_eq!(s.agree().1.as_deref(), Some(REQUIRED_TEXT));
    // Nine seats disable the box: its line goes and the submit runs.
    s.write("NumberInput", 0, "9");
    assert_eq!(s.agree().1, None);
    s.press(0);
    assert_eq!(s.local("sent"), Value::Num(1.0));
}

fn fields_in_a_dialog_or_a_popover_are_not_the_forms() {
    for (surface, end) in [
        (r#"<Dialog bind={local.open} title="More">"#, "</Dialog>"),
        (r#"<Popover bind={local.open} label="More">"#, "</Popover>"),
    ] {
        let src = SURFACE.replace("{surface}", surface).replace("{end}", end);
        // The host must allow a dialog; a popover asks nothing of it.
        let mut s = Shown::with(src, Rc::new(FixtureHost::default()));
        // Both fields are drawn once the surface is open.
        s.turn_on("open");
        let (pane, inner) = (s.pane.clone(), s.node("TextField", 1));
        assert_eq!(s.local("open"), Value::Bool(true), "{surface}");
        assert!(
            s.cx.update(|cx| pane.read(cx).input(inner).is_some()),
            "{surface}"
        );
        // The outer field stops the submit and says so; the inner one says nothing.
        s.press(1);
        assert_eq!(s.local("sent"), Value::Num(0.0), "{surface}");
        assert_eq!(s.field(0).0.as_deref(), Some(REQUIRED_TEXT), "{surface}");
        assert_eq!(s.field(1).0, None, "{surface}");
        // With the outer field filled the form is submitted, though the inner one is empty.
        s.write("TextField", 0, "Ada");
        s.press(1);
        assert_eq!(s.local("sent"), Value::Num(1.0), "{surface}");
        // The submit button on the surface is not the form's: only its own actions run.
        s.press(0);
        assert_eq!(s.local("inner"), Value::Num(1.0), "{surface}");
        assert_eq!(s.local("sent"), Value::Num(1.0), "{surface}");
    }
}

fn a_form_with_too_many_fields_says_why_it_is_not_submitted() {
    let rows = vec![r#"{ on: false, off: false }"#; MAX_FORM_FIELDS / 2 + 1].join(", ");
    let src = format!(
        r#"<View version="0.1" local={{{{ rows: [{rows}], sent: 0 }}}}>
  <Form onSubmit={{set(local.sent, local.sent + 1)}}>
    <Button type="submit">Send</Button>
    <Button type="reset">Clear</Button>
    <For each={{local.rows}} as="row"><Switch bind={{row.on}} /><Switch bind={{row.off}} /></For>
  </Form>
</View>"#
    );
    let mut s = Shown::with(src, Rc::new(DenyAll));
    let (pane, form) = (s.pane.clone(), s.node("Form", 0));
    let note = |s: &mut Shown| s.cx.update(|cx| pane.read(cx).form_note(form));
    assert_eq!(note(&mut s), None);
    s.press(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    assert_eq!(note(&mut s), Some(TOO_MANY_FIELDS_TEXT));
    // A reset takes the line away again.
    s.press(1);
    assert_eq!(note(&mut s), None);
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "a_submit_button_is_stopped_until_the_required_field_is_filled",
        a_submit_button_is_stopped_until_the_required_field_is_filled,
    ),
    (
        "enter_in_a_field_submits_the_form_around_it",
        enter_in_a_field_submits_the_form_around_it,
    ),
    (
        "a_reset_button_puts_the_fields_back",
        a_reset_button_puts_the_fields_back,
    ),
    (
        "broken_rules_show_their_own_lines_after_a_stopped_submit",
        broken_rules_show_their_own_lines_after_a_stopped_submit,
    ),
    (
        "a_disabled_field_neither_stops_the_submit_nor_shows_a_line",
        a_disabled_field_neither_stops_the_submit_nor_shows_a_line,
    ),
    (
        "fields_in_a_dialog_or_a_popover_are_not_the_forms",
        fields_in_a_dialog_or_a_popover_are_not_the_forms,
    ),
    (
        "a_form_with_too_many_fields_says_why_it_is_not_submitted",
        a_form_with_too_many_fields_says_why_it_is_not_submitted,
    ),
    (
        "a_submit_button_outside_a_form_only_runs_its_own_actions",
        a_submit_button_outside_a_form_only_runs_its_own_actions,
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
