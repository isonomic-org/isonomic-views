// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for the `Dialog` component: view content in a modal dialog that is open
//! while its bound value is true.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets,
    component::{WindowExt, input::InputEvent},
    px, size,
    test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::Limits;
use views_runtime::{DenyAll, FixtureHost, Frame, Host, MemoryStore};

const SRC: &str = r#"<View version="0.1" local={{ adding: false, name: "", rows: 1, closed: 0, items: [{open: false, note: ""}, {open: false, note: ""}] }}>
  <Button onClick={set(local.adding, true)}>Add</Button>
  <Text>{local.rows} rows</Text>
  <Dialog bind={local.adding} title="Add a row" description="It goes to the end of the list." onClose={set(local.closed, local.closed + 1)}>
    <TextField bind={local.name} label="Name" />
    <Button onClick={set(local.rows, local.rows + 1); set(local.adding, false)}>Add row</Button>
  </Dialog>
  <For each={local.items} as="it">
    <Button onClick={toggle(it.open)}>Note</Button>
    <Dialog bind={it.open} title="Note" dismissible={false}>
      <TextArea bind={it.note} label="Note" />
      <NumberInput bind={local.rows} label="Rows" />
    </Dialog>
  </For>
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

    /// Draw until deferred work (opening or closing a dialog) has landed.
    fn frames(&mut self) {
        for _ in 0..4 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    /// Run the `onClick` of the `nth` button in the document, in loop instance `inst`.
    fn click(&mut self, nth: usize, inst: Option<usize>) {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                let rt = p.runtime();
                let doc = rt.doc();
                let tagged = |tag: &str| -> Vec<_> {
                    doc.preorder()
                        .into_iter()
                        .filter(|id| doc.nodes[id].tag == tag)
                        .collect()
                };
                let frame = match inst {
                    Some(i) => rt.for_frames(tagged("For")[0], &Frame::root())[i].clone(),
                    None => Frame::root(),
                };
                rt.dispatch(tagged("Button")[nth], "onClick", &frame, Value::Null);
                cx.notify();
            })
        });
        self.frames();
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

    /// Dialogs the pane has open, and whether the window shows one.
    fn open(&mut self) -> (usize, bool) {
        let pane = self.pane.clone();
        let mine = self.cx.update(|cx| pane.read(cx).open_dialogs());
        let any = self
            .cx
            .update_window(self.h, |_, window, cx| window.has_active_dialog(cx))
            .expect("window");
        (mine, any)
    }
}

fn the_dialog_follows_its_value_and_its_content_works() {
    let mut s = Shown::with(Rc::new(FixtureHost::default()));
    assert_eq!(s.open(), (0, false));
    s.click(0, None);
    assert_eq!(s.open(), (1, true));
    // Type into the field inside the dialog: it is ordinary view content.
    let pane = s.pane.clone();
    let input = s.cx.update(|cx| {
        let p = pane.read(cx);
        p.input(p.find("TextField").expect("field")).expect("input")
    });
    s.window(|window, cx| {
        input.update(cx, |i, cx| {
            i.set_value("Jonas", window, cx);
            cx.emit(InputEvent::Change);
        })
    });
    assert_eq!(s.local("name"), Value::str("Jonas"));
    let again = s.cx.update(|cx| {
        let p = pane.read(cx);
        p.input(p.find("TextField").expect("field")).expect("input")
    });
    assert_eq!(
        input.entity_id(),
        again.entity_id(),
        "the field keeps its state"
    );
    // A button inside closes it by setting the value.
    s.click(1, None);
    assert_eq!(s.local("rows"), Value::Num(2.0));
    assert_eq!(s.open(), (0, false));
    assert_eq!(
        s.local("closed"),
        Value::Num(0.0),
        "onClose is for the reader"
    );
}

fn the_reader_closing_it_sets_the_value() {
    let mut s = Shown::with(Rc::new(FixtureHost::default()));
    s.click(0, None);
    s.window(|window, cx| window.press("escape", cx));
    assert_eq!(s.open(), (0, false));
    assert_eq!(s.local("adding"), Value::Bool(false));
    assert_eq!(s.local("closed"), Value::Num(1.0));
    // And it opens again.
    s.click(0, None);
    assert_eq!(s.open(), (1, true));
    s.window(|window, cx| window.click("close", cx));
    assert_eq!(s.open(), (0, false));
    assert_eq!(s.local("adding"), Value::Bool(false));
    assert_eq!(s.local("closed"), Value::Num(2.0));
}

fn a_dialog_in_a_loop_keeps_its_state_and_can_refuse_to_be_dismissed() {
    let mut s = Shown::with(Rc::new(FixtureHost::default()));
    s.click(2, Some(1));
    assert_eq!(s.open(), (1, true));
    let pane = s.pane.clone();
    let field = |s: &mut Shown| {
        let pane = pane.clone();
        s.cx.update(|cx| {
            let p = pane.read(cx);
            p.input(p.find("NumberInput").expect("field"))
                .map(|e| e.entity_id())
        })
    };
    let first = field(&mut s).expect("the number field of the open dialog");
    // Not dismissible: Escape leaves it open.
    s.window(|window, cx| window.press("escape", cx));
    assert_eq!(s.open(), (1, true));
    // Frames of the view alone do not drop the state of the dialog's content.
    s.cx.update(|cx| pane.update(cx, |_, cx| cx.notify()));
    s.frames();
    assert_eq!(field(&mut s), Some(first));
    // The view closes it.
    s.click(2, Some(1));
    assert_eq!(s.open(), (0, false));
    s.frames();
    assert_eq!(field(&mut s), None, "and then its state goes");
}

fn two_dialogs_stack_and_closing_the_lower_closes_both() {
    let mut s = Shown::with(Rc::new(FixtureHost::default()));
    s.click(2, Some(0));
    s.click(0, None);
    assert_eq!(s.open(), (2, true));
    // The lower one's value turns false: the upper one goes too, and its value follows.
    s.click(2, Some(0));
    assert_eq!(s.open(), (0, false));
    assert_eq!(s.local("adding"), Value::Bool(false));
}

fn an_edit_that_removes_the_node_closes_its_dialog() {
    let mut s = Shown::with(Rc::new(FixtureHost::default()));
    s.click(0, None);
    assert_eq!(s.open(), (1, true));
    let pane = s.pane.clone();
    let cut = SRC.replace(
        "bind={local.adding} title",
        "bind={local.name == \"x\"} title",
    );
    s.cx.update(|cx| pane.update(cx, |p, cx| p.set_source(&cut, cx)));
    s.frames();
    assert_eq!(s.open(), (0, false));
}

fn a_host_that_says_no_keeps_it_closed() {
    let mut s = Shown::with(Rc::new(DenyAll));
    s.click(0, None);
    assert_eq!(s.open(), (0, false));
    assert_eq!(s.local("adding"), Value::Bool(false));
    let pane = s.pane.clone();
    let diags = s.cx.update(|cx| pane.read(cx).diagnostics());
    assert!(diags.iter().any(|d| d.code == "action"), "{diags:?}");
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "the_dialog_follows_its_value_and_its_content_works",
        the_dialog_follows_its_value_and_its_content_works,
    ),
    (
        "the_reader_closing_it_sets_the_value",
        the_reader_closing_it_sets_the_value,
    ),
    (
        "a_dialog_in_a_loop_keeps_its_state_and_can_refuse_to_be_dismissed",
        a_dialog_in_a_loop_keeps_its_state_and_can_refuse_to_be_dismissed,
    ),
    (
        "two_dialogs_stack_and_closing_the_lower_closes_both",
        two_dialogs_stack_and_closing_the_lower_closes_both,
    ),
    (
        "an_edit_that_removes_the_node_closes_its_dialog",
        an_edit_that_removes_the_node_closes_its_dialog,
    ),
    (
        "a_host_that_says_no_keeps_it_closed",
        a_host_that_says_no_keeps_it_closed,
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
