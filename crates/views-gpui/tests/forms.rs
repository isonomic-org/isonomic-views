// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for the choice inputs and field types: `RadioGroup` and `Rating` pressed
//! and driven with the keyboard, password fields that hide what they hold, and help under a
//! checkbox.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, ElementId, Entity, HeadlessAppContext, WindowBounds,
    WindowOptions, assets::AllAssets, px, size, test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, Frame, MemoryStore};

const SRC: &str = r#"<View version="0.1" local={{ plan: "m", changes: 0, stars: 2, pw: "hunter22", mail: "", q: "", ok: false, tried: true }}>
  <RadioGroup bind={local.plan} label="Plan" required options={[{label: "Monthly", value: "m", description: "Cancel any time."}, {label: "Yearly", value: "y"}, "Lifetime"]} onChange={set(local.changes, local.changes + 1)} />
  <Rating bind={local.stars} label="Rating" />
  <TextField bind={local.pw} type="password" label="Password" />
  <TextField bind={local.mail} type="email" />
  <TextField bind={local.q} type="search" />
  <Checkbox bind={local.ok} label="I agree" description="Read the terms." error={local.tried && !local.ok ? "Agree to go on." : null} />
  <RadioGroup bind={local.plan} options={["m", "y"]} disabled />
</View>"#;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn new() -> Self {
        Self::of(SRC)
    }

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

    fn window(&mut self, act: impl FnOnce(&mut ui::Window, &mut ui::App)) {
        self.cx
            .update_window(self.h, |_, window, cx| act(window, cx))
            .expect("window");
        self.frames();
    }

    fn local(&mut self, field: &str) -> Value {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).runtime().get(&["local".into(), field.into()]))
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

    fn eid(&mut self, tag: &str, nth: usize) -> ElementId {
        let id = self.node(tag, nth);
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).opener_id(id, &Frame::root()))
    }

    /// Press part `part` (a radio's or a star's index) of the `nth` `tag` node.
    fn press(&mut self, tag: &str, nth: usize, part: usize) {
        let eid = self.eid(tag, nth);
        self.window(move |window, cx| window.within(eid).click(ElementId::from(part), cx));
    }

    fn shown(&mut self, tag: &str, nth: usize) -> String {
        let id = self.node(tag, nth);
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).shown(id).unwrap_or_default().to_string())
    }

    fn masked(&mut self, nth: usize) -> bool {
        let id = self.node("TextField", nth);
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let p = pane.read(cx);
            p.input(id)
                .expect("input")
                .read(cx)
                .presentation()
                .is_masked()
        })
    }
}

fn a_radio_group_stores_the_value_of_the_radio_pressed() {
    let mut s = Shown::new();
    assert_eq!(s.shown("RadioGroup", 0), "Monthly");
    s.press("RadioGroup", 0, 1);
    assert_eq!(s.local("plan"), Value::str("y"));
    assert_eq!(s.local("changes"), Value::Num(1.0));
    assert_eq!(s.shown("RadioGroup", 0), "Yearly");
    // A plain text option is its own value.
    s.press("RadioGroup", 0, 2);
    assert_eq!(s.local("plan"), Value::str("Lifetime"));
    // Pressing the chosen radio again changes nothing.
    s.press("RadioGroup", 0, 2);
    assert_eq!(s.local("changes"), Value::Num(2.0));
    // Moving the focus forward stops on the chosen radio; the arrow keys move the choice,
    // wrapping at the end.
    s.window(|window, cx| window.focus_next(cx));
    s.window(|window, cx| window.press("down", cx));
    assert_eq!(s.local("plan"), Value::str("m"));
    assert_eq!(s.local("changes"), Value::Num(3.0));
    // The group follows the state: the second group shows the value set by the first.
    assert_eq!(s.shown("RadioGroup", 1), "m");
}

fn a_disabled_radio_group_ignores_the_pointer() {
    let mut s = Shown::new();
    s.press("RadioGroup", 1, 1);
    assert_eq!(s.local("plan"), Value::str("m"));
    assert_eq!(s.local("changes"), Value::Num(0.0));
}

fn a_rating_stores_the_star_pressed_and_steps_down_from_the_last() {
    // Alone in the view, so the stars start where the view's padding ends. The library does
    // not register the stars for lookup, so they are pressed by position.
    const ONE: &str = r#"<View version="0.1" local={{ stars: 2, changes: 0 }}><Rating bind={local.stars} onChange={set(local.changes, local.changes + 1)} /></View>"#;
    let mut s = Shown::of(ONE);
    assert_eq!(s.shown("Rating", 0), "2");
    let press = |s: &mut Shown, x: f32| {
        let at = ui::point(px(x), px(26.));
        s.window(move |window, cx| window.drag(at, at, cx));
        s.local("stars").as_num().unwrap_or(-1.0)
    };
    // The fourth star of five, each a 16-pixel icon in a 2-pixel margin.
    let n = press(&mut s, 16. + 20. * 3. + 10.);
    assert_eq!(n, 4.0);
    assert_eq!(s.shown("Rating", 0), "4");
    // The last lit star, pressed again, lowers the rating by one.
    assert_eq!(press(&mut s, 16. + 20. * 3. + 10.), 3.0);
    assert_eq!(s.local("changes"), Value::Num(2.0));
    // Past the last star nothing happens.
    assert_eq!(press(&mut s, 400.), 3.0);
}

fn a_password_field_hides_its_text_until_its_type_changes() {
    let mut s = Shown::new();
    assert!(s.masked(0), "a password is hidden");
    assert!(!s.masked(1) && !s.masked(2), "email and search are shown");
    let pane = s.pane.clone();
    s.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            let edited = SRC.replace(r#"type="password""#, r#"type="text""#);
            p.set_source(&edited, cx);
        })
    });
    s.frames();
    assert!(!s.masked(0), "a text field shows what it holds");
    assert_eq!(s.local("pw"), Value::str("hunter22"));
    s.cx.update(|cx| pane.update(cx, |p, cx| drop(p.set_source(SRC, cx))));
    s.frames();
    assert!(s.masked(0), "and hides it again as a password");
}

fn a_checkbox_shows_its_error_then_its_help() {
    let mut s = Shown::new();
    let id = s.node("Checkbox", 0);
    let pane = s.pane.clone();
    let note = |s: &mut Shown| {
        let pane = pane.clone();
        s.cx.update(|cx| pane.read(cx).field(id).cloned().expect("note"))
    };
    assert_eq!(note(&mut s).error.as_deref(), Some("Agree to go on."));
    let path = ["local".to_string(), "ok".to_string()];
    s.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            p.runtime().set(&path, Value::Bool(true)).expect("set");
            cx.notify();
        })
    });
    s.frames();
    let n = note(&mut s);
    assert_eq!(
        (n.error, n.description.as_deref()),
        (None, Some("Read the terms."))
    );
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "a_radio_group_stores_the_value_of_the_radio_pressed",
        a_radio_group_stores_the_value_of_the_radio_pressed,
    ),
    (
        "a_disabled_radio_group_ignores_the_pointer",
        a_disabled_radio_group_ignores_the_pointer,
    ),
    (
        "a_rating_stores_the_star_pressed_and_steps_down_from_the_last",
        a_rating_stores_the_star_pressed_and_steps_down_from_the_last,
    ),
    (
        "a_password_field_hides_its_text_until_its_type_changes",
        a_password_field_hides_its_text_until_its_type_changes,
    ),
    (
        "a_checkbox_shows_its_error_then_its_help",
        a_checkbox_shows_its_error_then_its_help,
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
