// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for the `Menu` and `Popover` components, driven with the pointer and
//! the keyboard as a reader would.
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
use views_runtime::{FixtureHost, Frame, MemoryStore};

const SRC: &str = r#"<View version="0.1" local={{ picked: "", n: 0, shown: false, name: "", off: true, rows: [{name: "a"}, {name: "b"}] }}>
  <Menu label="Actions">
    <MenuItem label="First" onClick={set(local.picked, "first")} />
    <MenuItem label="Never" disabled onClick={set(local.picked, "never")} />
    <Divider />
    <If when={local.n == 0}>
      <MenuItem label="Third" tone="danger" onClick={set(local.picked, "third"); set(local.n, local.n + 1)} />
    </If>
  </Menu>
  <For each={local.rows} as="r">
    <Menu label="Row" size="sm" align="end">
      <MenuItem label="Pick" onClick={set(local.picked, r.name)} />
    </Menu>
  </For>
  <Popover label="Details">
    <TextField bind={local.name} label="Name" />
  </Popover>
  <Button onClick={toggle(local.shown)}>Show</Button>
  <Popover label="Bound" bind={local.shown} width="sm">
    <Button onClick={set(local.shown, false)}>Done</Button>
  </Popover>
  <Popover label="Off" disabled={local.off}><Text>Hidden</Text></Popover>
  <Menu label="Empty"></Menu>
  <Menu label="Mode">
    <If when={local.n == 0}><MenuItem label="Start" onClick={set(local.picked, "start")} /></If>
    <Else when={local.n == 1}><MenuItem label="Next" onClick={set(local.picked, "next")} /></Else>
    <Else><MenuItem label="Done" onClick={set(local.picked, "done")} /></Else>
  </Menu>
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
                                Rc::new(FixtureHost::default()),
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

    /// The `nth` node with this tag, in document order.
    fn node(&mut self, tag: &str, nth: usize) -> NodeId {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let p = pane.read(cx);
            let doc = p.runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == tag)
                .nth(nth)
                .expect("node")
        })
    }

    /// Press the button of the `nth` `tag` node (a Menu, a Popover or a Button), in loop
    /// instance `inst`.
    fn press_opener(&mut self, tag: &str, nth: usize, inst: Option<usize>) {
        let id = self.node(tag, nth);
        let each = self.node("For", 0);
        let pane = self.pane.clone();
        let eid = self.cx.update(|cx| {
            let p = pane.read(cx);
            let frame = match inst {
                Some(i) => p.runtime().for_frames(each, &Frame::root())[i].clone(),
                None => Frame::root(),
            };
            p.opener_id(id, &frame)
        });
        self.window(|window, cx| window.click(eid, cx));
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

    fn set_local(&mut self, field: &str, v: Value) {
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

    fn popovers(&mut self) -> usize {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).open_popovers())
    }

    fn field(&mut self) -> Option<Entity<ui::component::input::InputState>> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let p = pane.read(cx);
            p.input(p.find("TextField").expect("field"))
        })
    }
}

fn choosing_an_item_runs_its_actions() {
    let mut s = Shown::new();
    s.press_opener("Menu", 0, None);
    s.key("down");
    s.key("enter");
    assert_eq!(s.local("picked"), Value::str("first"));
    // The disabled item is passed over, and the item inside the `If` is the last.
    s.press_opener("Menu", 0, None);
    s.key("up");
    s.key("enter");
    assert_eq!(s.local("picked"), Value::str("third"));
    assert_eq!(s.local("n"), Value::Num(1.0));
    // The menu is read again each time it opens: the `If` is now false.
    s.press_opener("Menu", 0, None);
    s.key("up");
    s.key("enter");
    assert_eq!(s.local("picked"), Value::str("first"));
    // Escape closes it without choosing.
    s.press_opener("Menu", 0, None);
    s.key("escape");
    s.key("enter");
    assert_eq!(s.local("n"), Value::Num(1.0));
}

fn a_menu_in_a_loop_acts_on_its_own_row() {
    let mut s = Shown::new();
    s.press_opener("Menu", 1, Some(1));
    s.key("down");
    s.key("enter");
    assert_eq!(s.local("picked"), Value::str("b"));
    s.press_opener("Menu", 1, Some(0));
    s.key("down");
    s.key("enter");
    assert_eq!(s.local("picked"), Value::str("a"));
}

fn a_menu_shows_one_branch_of_an_if_else_chain() {
    let mut s = Shown::new();
    for (n, want) in [(0.0, "start"), (1.0, "next"), (7.0, "done")] {
        s.set_local("n", Value::Num(n));
        // One item only: the first and the last item are the same one.
        for key in ["down", "up"] {
            s.set_local("picked", Value::str(""));
            s.press_opener("Menu", 3, None);
            s.key(key);
            s.key("enter");
            assert_eq!(s.local("picked"), Value::str(want), "n = {n}, {key}");
        }
    }
}

fn a_popover_opens_beside_its_button_and_keeps_the_state_inside() {
    let mut s = Shown::new();
    assert_eq!(s.popovers(), 0);
    assert!(s.field().is_none(), "closed content is not built");
    s.press_opener("Popover", 0, None);
    assert_eq!(s.popovers(), 1);
    let input = s.field().expect("the field in the open popover");
    s.window(|window, cx| {
        input.update(cx, |i, cx| {
            i.set_value("Mei", window, cx);
            cx.emit(InputEvent::Change);
        })
    });
    assert_eq!(s.local("name"), Value::str("Mei"));
    // Frames of the view do not drop the state of the popover's content.
    let pane = s.pane.clone();
    s.cx.update(|cx| pane.update(cx, |_, cx| cx.notify()));
    s.frames();
    assert_eq!(
        s.field().map(|e| e.entity_id()),
        Some(input.entity_id()),
        "the field keeps its state"
    );
    // Escape closes it.
    s.key("escape");
    assert_eq!(s.popovers(), 0);
    assert_eq!(s.local("name"), Value::str("Mei"));
}

fn a_bound_popover_follows_its_value_both_ways() {
    let mut s = Shown::new();
    // An action opens it.
    s.press_opener("Button", 0, None);
    assert_eq!(s.local("shown"), Value::Bool(true));
    assert_eq!(s.popovers(), 1);
    // A button inside closes it by setting the value.
    s.press_opener("Button", 1, None);
    assert_eq!(s.local("shown"), Value::Bool(false));
    assert_eq!(s.popovers(), 0);
    // The reader opening and closing it sets the value.
    s.press_opener("Popover", 1, None);
    assert_eq!(s.local("shown"), Value::Bool(true));
    assert_eq!(s.popovers(), 1);
    s.key("escape");
    assert_eq!(s.local("shown"), Value::Bool(false));
    assert_eq!(s.popovers(), 0);
}

fn a_disabled_popover_and_an_empty_menu_do_not_open() {
    let mut s = Shown::new();
    s.press_opener("Popover", 2, None);
    assert_eq!(s.popovers(), 0);
    s.press_opener("Menu", 2, None);
    s.key("down");
    s.key("enter");
    assert_eq!(s.local("picked"), Value::str(""));
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "choosing_an_item_runs_its_actions",
        choosing_an_item_runs_its_actions,
    ),
    (
        "a_menu_in_a_loop_acts_on_its_own_row",
        a_menu_in_a_loop_acts_on_its_own_row,
    ),
    (
        "a_popover_opens_beside_its_button_and_keeps_the_state_inside",
        a_popover_opens_beside_its_button_and_keeps_the_state_inside,
    ),
    (
        "a_bound_popover_follows_its_value_both_ways",
        a_bound_popover_follows_its_value_both_ways,
    ),
    (
        "a_menu_shows_one_branch_of_an_if_else_chain",
        a_menu_shows_one_branch_of_an_if_else_chain,
    ),
    (
        "a_disabled_popover_and_an_empty_menu_do_not_open",
        a_disabled_popover_and_an_empty_menu_do_not_open,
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
