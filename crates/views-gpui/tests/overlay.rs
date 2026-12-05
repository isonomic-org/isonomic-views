// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for what a view shows outside its own box: notifications and the
//! question of a `confirm` action, and text a `copy` action puts on the clipboard.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets, component::WindowExt, point, px, size, test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::Limits;
use views_runtime::{DenyAll, FixtureHost, Host, MemoryStore};

const SRC: &str = r#"<View version="0.1" local={{ rows: 3, said: 0 }}>
  <Button onClick={confirm({title: "Remove a row?", text: "This cannot be undone.", ok: "Remove", tone: "danger"}); set(local.rows, local.rows - 1); notify("Row removed", "success")}>Remove</Button>
  <Text>{local.rows} rows</Text>
  <Button onClick={call("save"); set(local.rows, 9); notify("Saved")}>Save</Button>
  <Button onClick={copy("INV-" + padStart(local.rows, 4, "0"))}>Copy</Button>
</View>"#;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn with(host: Rc<dyn Host>) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let (h, pane) = cx
            .update(|cx| {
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
                            ViewPane::with_host(SRC, host, MemoryStore::handle(), Limits::default())
                        })
                    },
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane };
        s.frames();
        s
    }

    /// Draw until deferred work (opening a dialog, pushing a notification) has landed.
    fn frames(&mut self) {
        for _ in 0..3 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    /// Press the view's button, which sits at the top left of the window.
    fn press_remove(&mut self) {
        let at = point(px(48.), px(30.));
        self.cx
            .update_window(self.h, |_, window, cx| window.drag(at, at, cx))
            .expect("click");
        self.frames();
    }

    fn dialog(&mut self, act: impl FnOnce(&mut ui::Window, &mut ui::App)) {
        self.cx
            .update_window(self.h, |_, window, cx| act(window, cx))
            .expect("dialog");
        self.frames();
    }

    fn rows(&mut self) -> Value {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.read(cx)
                .runtime()
                .get(&["local".into(), "rows".into()])
        })
    }

    /// Whether a dialog is open, a question is waiting, and how many notifications show.
    fn state(&mut self) -> (bool, bool, usize) {
        let pane = self.pane.clone();
        let asking = self
            .cx
            .update(|cx| pane.read(cx).runtime().asking().is_some());
        let (open, notes) = self
            .cx
            .update_window(self.h, |_, window, cx| {
                (window.has_active_dialog(cx), window.notifications(cx).len())
            })
            .expect("window");
        (open, asking, notes)
    }
}

fn agreeing_runs_the_rest_and_shows_the_notification() {
    let mut s = Shown::with(Rc::new(FixtureHost::default()));
    assert_eq!(s.state(), (false, false, 0));
    s.press_remove();
    assert_eq!(s.state(), (true, true, 0), "the dialog is open");
    assert_eq!(s.rows(), Value::Num(3.0), "nothing ran yet");
    s.dialog(|window, cx| window.click("ok", cx));
    assert_eq!(s.rows(), Value::Num(2.0));
    assert_eq!(s.state(), (false, false, 1));
    let pane = s.pane.clone();
    assert_eq!(s.cx.update(|cx| pane.read(cx).overlay_counts()), (1, 1));
}

fn enter_agrees_too() {
    let mut s = Shown::with(Rc::new(FixtureHost::default()));
    s.press_remove();
    s.dialog(|window, cx| window.press("enter", cx));
    assert_eq!(s.rows(), Value::Num(2.0));
    assert_eq!(s.state(), (false, false, 1));
}

fn cancel_and_escape_change_nothing() {
    let mut s = Shown::with(Rc::new(FixtureHost::default()));
    s.press_remove();
    s.dialog(|window, cx| window.click("cancel", cx));
    assert_eq!(s.rows(), Value::Num(3.0));
    assert_eq!(s.state(), (false, false, 0));
    // The view can ask again, and Escape declines as well.
    s.press_remove();
    assert_eq!(s.state(), (true, true, 0));
    s.dialog(|window, cx| window.press("escape", cx));
    assert_eq!(s.rows(), Value::Num(3.0));
    assert_eq!(s.state(), (false, false, 0));
}

fn a_dialog_closed_from_outside_counts_as_declined() {
    let mut s = Shown::with(Rc::new(FixtureHost::default()));
    s.press_remove();
    s.dialog(|window, cx| window.close_all_dialogs(cx));
    let pane = s.pane.clone();
    s.cx.update(|cx| pane.update(cx, |_, cx| cx.notify()));
    s.frames();
    assert_eq!(s.rows(), Value::Num(3.0));
    assert_eq!(s.state(), (false, false, 0));
    s.press_remove();
    assert_eq!(s.state(), (true, true, 0), "and the view can ask again");
}

fn a_host_that_says_no_shows_nothing_and_runs_nothing() {
    let mut s = Shown::with(Rc::new(DenyAll));
    s.press_remove();
    assert_eq!(s.state(), (false, false, 0));
    assert_eq!(s.rows(), Value::Num(3.0));
    let pane = s.pane.clone();
    let diags = s.cx.update(|cx| pane.read(cx).diagnostics());
    assert!(diags.iter().any(|d| d.code == "action"), "{diags:?}");
}

fn an_answer_that_comes_later_runs_the_rest_and_shows_its_notification() {
    let host = Rc::new(FixtureHost::default().with_later("save"));
    let mut s = Shown::with(host.clone());
    let pane = s.pane.clone();
    let pending = |s: &mut Shown| {
        let pane = pane.clone();
        s.cx.update(|cx| {
            let path = ["request".into(), "save".into(), "pending".into()];
            pane.read(cx).runtime().get(&path)
        })
    };
    s.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            let rt = p.runtime();
            let doc = rt.doc();
            let save = doc
                .preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == "Button")
                .nth(1)
                .expect("button");
            rt.dispatch(save, "onClick", &views_runtime::Frame::root(), Value::Null);
            cx.notify();
        })
    });
    s.frames();
    assert_eq!(pending(&mut s), Value::Bool(true));
    assert_eq!((s.rows(), s.state().2), (Value::Num(3.0), 0));
    let ticket = host.asked.borrow()[0].0;
    s.cx.update(|cx| pane.update(cx, |p, cx| p.settle(ticket, Ok(Value::Null), cx)));
    s.frames();
    assert_eq!(pending(&mut s), Value::Bool(false));
    assert_eq!((s.rows(), s.state().2), (Value::Num(9.0), 1));
}

/// Click the `nth` button with the pointer, and draw.
fn click_button(s: &mut Shown, nth: usize) {
    let pane = s.pane.clone();
    let eid = s.cx.update(|cx| {
        let p = pane.read(cx);
        let doc = p.runtime().doc();
        let id = doc
            .preorder()
            .into_iter()
            .filter(|id| doc.nodes[id].tag == "Button")
            .nth(nth)
            .expect("button");
        p.opener_id(id, &views_runtime::Frame::root())
    });
    s.dialog(|window, cx| window.click(eid, cx));
}

fn copy_puts_the_text_on_the_clipboard() {
    let host = Rc::new(FixtureHost::default());
    let mut s = Shown::with(host.clone());
    click_button(&mut s, 2);
    let pane = s.pane.clone();
    let last =
        s.cx.update(|cx| pane.read(cx).last_copied().map(String::from));
    assert_eq!(last.as_deref(), Some("INV-0003"));
    assert_eq!(*host.copied.borrow(), ["INV-0003"]);
    let board =
        s.cx.update(|cx| cx.read_from_clipboard().and_then(|c| c.text()));
    assert_eq!(board.as_deref(), Some("INV-0003"));
}

fn a_host_that_says_no_copies_nothing() {
    let mut s = Shown::with(Rc::new(DenyAll));
    click_button(&mut s, 2);
    let pane = s.pane.clone();
    let last =
        s.cx.update(|cx| pane.read(cx).last_copied().map(String::from));
    assert_eq!(last, None);
    let diags = s.cx.update(|cx| pane.read(cx).diagnostics());
    assert!(diags.iter().any(|d| d.code == "action"), "{diags:?}");
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "copy_puts_the_text_on_the_clipboard",
        copy_puts_the_text_on_the_clipboard,
    ),
    (
        "a_host_that_says_no_copies_nothing",
        a_host_that_says_no_copies_nothing,
    ),
    (
        "an_answer_that_comes_later_runs_the_rest_and_shows_its_notification",
        an_answer_that_comes_later_runs_the_rest_and_shows_its_notification,
    ),
    (
        "agreeing_runs_the_rest_and_shows_the_notification",
        agreeing_runs_the_rest_and_shows_the_notification,
    ),
    ("enter_agrees_too", enter_agrees_too),
    (
        "cancel_and_escape_change_nothing",
        cancel_and_escape_change_nothing,
    ),
    (
        "a_dialog_closed_from_outside_counts_as_declined",
        a_dialog_closed_from_outside_counts_as_declined,
    ),
    (
        "a_host_that_says_no_shows_nothing_and_runs_nothing",
        a_host_that_says_no_shows_nothing_and_runs_nothing,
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
