// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for `Combobox` and `Select multiple`: choosing with the pointer and the
//! keyboard, the search box, the bound list following the state, and both inside a `Form`
//! and a `For`.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, ElementId, Entity, HeadlessAppContext, Role, WindowBounds,
    WindowOptions,
    assets::AllAssets,
    px, size,
    test::{TestQueryExt, TestWindowExt},
};
use views_expr::Value;
use views_gpui::{ComboEntity, ViewPane};
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, MemoryStore, REQUIRED_TEXT};

const SRC: &str = r#"<View version="0.1" local={{ fruit: null, tags: ["b"], n: 0, last: null }}>
  <Combobox bind={local.fruit} label="Fruit" options={["Apple", "Carrot", {label: "Broccoli", value: "br"}, "Pear"]} empty="No match" onChange={set(local.n, local.n + 1); set(local.last, event)} />
  <Select multiple bind={local.tags} label="Tags" options={[{label: "Alpha", value: "a"}, {label: "Beta", value: "b"}, {label: "Gamma", value: "c"}]} onChange={set(local.n, local.n + 1); set(local.last, event)} />
  <Combobox multiple bind={local.tags} options={[{label: "Alpha", value: "a"}, {label: "Beta", value: "b"}]} disabled />
</View>"#;

/// The height of a row in the open list, and the inset above the first one.
const ROW: f32 = 32.;
const INSET: f32 = 4.;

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

    fn window<R>(&mut self, act: impl FnOnce(&mut ui::Window, &mut ui::App) -> R) -> R {
        let r = self
            .cx
            .update_window(self.h, |_, window, cx| act(window, cx))
            .expect("window");
        self.frames();
        r
    }

    fn key(&mut self, key: &'static str) {
        self.window(|window, cx| window.press(key, cx));
    }

    /// Type into what has the focus, one key at a time.
    fn type_in(&mut self, text: &'static str) {
        self.window(|window, cx| window.input(text, cx));
    }

    fn local(&mut self, field: &str) -> Value {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).runtime().get(&["local".into(), field.into()]))
    }

    /// Set a field of local state, as an action of the view does.
    fn set(&mut self, field: &str, v: Value) {
        let (pane, path) = (self.pane.clone(), ["local".into(), field.into()]);
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.runtime().set(&path, v).expect("set");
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

    fn state(&mut self, tag: &str, nth: usize) -> Entity<ComboEntity> {
        let (pane, id) = (self.pane.clone(), self.node(tag, nth));
        self.cx
            .update(|cx| pane.read(cx).combobox(id).expect("combobox"))
    }

    /// The `nth` dropdown on screen, top to bottom.
    fn eid(&mut self, nth: usize) -> ElementId {
        self.window(|window, _| {
            let all = window.find_all_by_role(Role::ComboBox);
            all[nth].path().last().cloned().expect("id")
        })
    }

    fn is_open(&mut self, nth: usize) -> bool {
        let eid = self.eid(nth);
        self.window(|window, _| window.find(eid).expanded() == Some(true))
    }

    /// Press the `nth` dropdown, as the reader does to open or close it.
    fn press(&mut self, nth: usize) {
        let eid = self.eid(nth);
        self.window(|window, cx| window.click(eid, cx));
    }

    /// Open the `nth` dropdown if it is closed and press `row` of its list. The rows are not
    /// registered for lookup, so they are pressed by position: under the search box when
    /// there is one, else under the dropdown.
    fn pick(&mut self, nth: usize, row: usize) {
        if !self.is_open(nth) {
            self.press(nth);
        }
        let eid = self.eid(nth);
        let at = self.window(|window, _| {
            let b = window.find(eid).bounds();
            let top = match window.try_find_by_label("Search...") {
                Some(search) => search.bounds().bottom(),
                None => b.bottom() + px(6.),
            };
            let y = top + px(INSET + ROW * row as f32 + ROW / 2.);
            ui::point(b.origin.x + px(40.), y)
        });
        self.window(|window, cx| window.drag(at, at, cx));
    }

    /// The places of the options that carry a tick.
    fn ticked(&mut self, tag: &str, nth: usize) -> Vec<usize> {
        let state = self.state(tag, nth);
        let mut v = self.cx.update(|cx| state.read(cx).selected_values());
        v.sort_unstable();
        v
    }

    fn shown(&mut self, tag: &str, nth: usize) -> String {
        let (pane, id) = (self.pane.clone(), self.node(tag, nth));
        self.cx
            .update(|cx| pane.read(cx).shown(id).unwrap_or_default().to_string())
    }
}

fn list(items: &[&str]) -> Value {
    Value::list(items.iter().map(|s| Value::str(*s)).collect())
}

fn a_combobox_stores_the_option_chosen_and_closes() {
    let mut s = Shown::new();
    assert_eq!(s.shown("Combobox", 0), "");
    s.pick(0, 1);
    assert_eq!(s.local("fruit"), Value::str("Carrot"));
    assert_eq!(
        (s.local("n"), s.local("last")),
        (Value::Num(1.0), Value::str("Carrot"))
    );
    assert!(!s.is_open(0), "the list closes after a choice");
    assert_eq!(s.shown("Combobox", 0), "Carrot");
    assert_eq!(s.ticked("Combobox", 0), vec![1]);
    // A record option stores its value and shows its label.
    s.pick(0, 2);
    assert_eq!(s.local("fruit"), Value::str("br"));
    assert_eq!(s.local("last"), Value::str("br"));
    assert_eq!(s.shown("Combobox", 0), "Broccoli");
}

fn a_combobox_is_chosen_from_with_the_keyboard() {
    let mut s = Shown::new();
    s.press(0);
    assert!(s.is_open(0));
    s.key("down");
    s.key("down");
    s.key("enter");
    assert_eq!(s.local("fruit"), Value::str("Carrot"));
    assert!(!s.is_open(0));
    // Escape closes the list without choosing.
    s.press(0);
    s.key("down");
    s.key("escape");
    assert!(!s.is_open(0));
    assert_eq!(s.local("fruit"), Value::str("Carrot"));
    assert_eq!(s.local("n"), Value::Num(1.0));
}

fn the_search_box_narrows_the_options() {
    let mut s = Shown::new();
    s.press(0);
    s.type_in("ro");
    let state = s.state("Combobox", 0);
    let query = s.cx.update(|cx| state.read(cx).query(cx).to_string());
    assert_eq!(query, "ro");
    // Only Carrot and Broccoli hold "ro": the second row is now Broccoli.
    s.pick(0, 1);
    assert_eq!(s.local("fruit"), Value::str("br"));
    // A search that matches nothing leaves nothing to choose.
    s.press(0);
    s.type_in("zz");
    s.key("down");
    s.key("enter");
    assert_eq!(s.local("fruit"), Value::str("br"));
    assert_eq!(s.local("n"), Value::Num(1.0));
}

fn a_select_with_multiple_ticks_and_clears_options_in_the_order_chosen() {
    let mut s = Shown::new();
    assert_eq!(s.shown("Select", 0), "Beta");
    s.pick(1, 2);
    assert_eq!(s.local("tags"), list(&["b", "c"]));
    assert!(s.is_open(1), "the list stays open");
    s.pick(1, 0);
    assert_eq!(s.local("tags"), list(&["b", "c", "a"]));
    assert_eq!(s.local("last"), list(&["b", "c", "a"]));
    assert_eq!(s.shown("Select", 0), "Beta, Gamma, Alpha");
    assert_eq!(s.ticked("Select", 0), vec![0, 1, 2]);
    // Ticking an option again takes it out; the others keep their order.
    s.pick(1, 2);
    assert_eq!(s.local("tags"), list(&["b", "a"]));
    assert_eq!(s.local("n"), Value::Num(3.0));
    assert!(s.is_open(1));
    s.key("escape");
    assert!(!s.is_open(1));
}

fn a_select_with_multiple_ticks_with_the_keyboard() {
    let mut s = Shown::new();
    s.press(1);
    // The list opens on the ticked option; Enter clears it and keeps the list open.
    s.key("enter");
    assert_eq!(s.local("tags"), list(&[]));
    s.key("down");
    s.key("enter");
    assert_eq!(s.local("tags"), list(&["c"]));
    assert!(s.is_open(1));
}

fn the_dropdowns_follow_the_state() {
    let mut s = Shown::new();
    s.set("tags", list(&["c", "a"]));
    assert_eq!(s.shown("Select", 0), "Gamma, Alpha");
    assert_eq!(s.ticked("Select", 0), vec![0, 2]);
    // The disabled one shows the same list: only the options it has.
    assert_eq!(s.shown("Combobox", 1), "Alpha");
    assert_eq!(s.ticked("Combobox", 1), vec![0]);
    s.set("fruit", Value::str("Pear"));
    assert_eq!(s.shown("Combobox", 0), "Pear");
    assert_eq!(s.ticked("Combobox", 0), vec![3]);
    s.set("tags", Value::Null);
    assert_eq!(s.shown("Select", 0), "");
    assert_eq!(s.ticked("Select", 0), Vec::<usize>::new());
    // Nothing of this was the reader's doing.
    assert_eq!(s.local("n"), Value::Num(0.0));
}

fn a_disabled_dropdown_does_not_open() {
    let mut s = Shown::new();
    s.press(2);
    assert!(!s.is_open(2));
    s.key("enter");
    assert_eq!(s.local("tags"), list(&["b"]));
}

fn a_held_value_that_is_not_an_option_stays() {
    let mut s = Shown::new();
    s.set("tags", list(&["zz", "b"]));
    assert_eq!(s.shown("Select", 0), "Beta");
    s.pick(1, 0);
    assert_eq!(s.local("tags"), list(&["zz", "b", "a"]));
    s.pick(1, 1);
    assert_eq!(s.local("tags"), list(&["zz", "a"]));
}

fn new_options_keep_what_is_still_there() {
    const OPTS: &str = r#"<View version="0.1" local={{ opts: ["x", "y", "z"], tags: ["y", "z"] }}>
  <Combobox multiple bind={local.tags} options={local.opts} />
</View>"#;
    let mut s = Shown::of(OPTS);
    let before = s.state("Combobox", 0);
    assert_eq!(s.ticked("Combobox", 0), vec![1, 2]);
    s.set("opts", list(&["z", "w"]));
    let after = s.state("Combobox", 0);
    assert_eq!(before.entity_id(), after.entity_id(), "the list takes them");
    assert_eq!(s.ticked("Combobox", 0), vec![0]);
    assert_eq!(s.shown("Combobox", 0), "z");
    assert_eq!(s.local("tags"), list(&["y", "z"]));
    // "y" is no option now but is still held; the new option follows it.
    s.pick(0, 1);
    assert_eq!(s.local("tags"), list(&["y", "z", "w"]));
    s.set("opts", list(&["w", "y"]));
    assert_eq!(s.ticked("Combobox", 0), vec![0, 1]);
    assert_eq!(s.shown("Combobox", 0), "y, w");
}

fn an_open_list_stays_open_and_lists_the_new_options() {
    const OPTS: &str = r#"<View version="0.1" local={{ opts: ["x", "y"], one: null }}>
  <Combobox bind={local.one} options={local.opts} />
</View>"#;
    let mut s = Shown::of(OPTS);
    s.press(0);
    assert!(s.is_open(0));
    // As many options as before, then more.
    s.set("opts", list(&["p", "q"]));
    assert!(s.is_open(0), "the list stays open");
    s.pick(0, 1);
    assert_eq!(s.local("one"), Value::str("q"));
    s.press(0);
    s.set("opts", list(&["p", "q", "r"]));
    assert!(s.is_open(0));
    s.pick(0, 2);
    assert_eq!(s.local("one"), Value::str("r"));
}

fn the_empty_text_shows_when_the_search_matches_nothing() {
    let mut s = Shown::new();
    let shows = |s: &mut Shown| {
        s.window(|window, _| {
            let texts = ui::base::test_support::texts(window);
            texts.iter().any(|t| t.text() == "No match" && t.visible())
        })
    };
    s.press(0);
    assert!(!shows(&mut s), "every option matches nothing typed");
    s.type_in("zz");
    assert!(shows(&mut s));
    s.key("backspace");
    s.key("backspace");
    assert!(!shows(&mut s));
}

const FORM: &str = r#"<View version="0.1" local={{ tags: [], one: null, extra: ["b"], sent: 0 }}>
  <Form onSubmit={set(local.sent, local.sent + 1)}>
    <Select multiple bind={local.tags} label="Tags" required options={[{label: "Alpha", value: "a"}, {label: "Beta", value: "b"}]} />
    <Combobox bind={local.one} label="One" required options={["Apple", "Pear"]} />
    <Combobox multiple bind={local.extra} label="Extra" options={[{label: "Alpha", value: "a"}, {label: "Beta", value: "b"}]} />
    <Button type="submit">Send</Button>
    <Button type="reset">Start over</Button>
  </Form>
</View>"#;

impl Shown {
    fn submit(&mut self, nth: usize) {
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

fn a_required_dropdown_stops_the_submit_until_something_is_chosen() {
    let mut s = Shown::of(FORM);
    s.submit(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    assert_eq!(s.error("Select", 0).as_deref(), Some(REQUIRED_TEXT));
    assert_eq!(s.error("Combobox", 0).as_deref(), Some(REQUIRED_TEXT));
    assert_eq!(s.error("Combobox", 1), None);
    s.pick(0, 1);
    assert_eq!(s.local("tags"), list(&["b"]));
    assert_eq!(s.error("Select", 0), None);
    s.key("escape");
    s.submit(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    s.pick(1, 0);
    assert_eq!(s.error("Combobox", 0), None);
    s.submit(0);
    assert_eq!(s.local("sent"), Value::Num(1.0));
}

fn a_reset_puts_the_declared_lists_back() {
    let mut s = Shown::of(FORM);
    s.pick(0, 0);
    s.key("escape");
    s.pick(2, 0);
    s.key("escape");
    assert_eq!(s.local("tags"), list(&["a"]));
    assert_eq!(s.local("extra"), list(&["b", "a"]));
    s.submit(1);
    assert_eq!(s.local("tags"), list(&[]));
    assert_eq!(s.local("extra"), list(&["b"]));
    assert_eq!(s.shown("Select", 0), "");
    assert_eq!(s.ticked("Select", 0), Vec::<usize>::new());
    assert_eq!(s.shown("Combobox", 1), "Beta");
    assert_eq!(s.ticked("Combobox", 1), vec![1]);
}

fn a_dropdown_in_a_row_writes_to_that_row() {
    const ROWS: &str = r#"<View version="0.1" local={{ rows: [{tags: ["a"]}, {tags: []}] }}>
  <For each={local.rows} as="item">
    <Select multiple bind={item.tags} options={[{label: "Alpha", value: "a"}, {label: "Beta", value: "b"}]} />
  </For>
</View>"#;
    let mut s = Shown::of(ROWS);
    s.pick(1, 1);
    s.key("escape");
    let rows = s.local("rows");
    let tags = |i: usize| rows.as_list().expect("rows")[i].field("tags");
    assert_eq!(tags(0), list(&["a"]));
    assert_eq!(tags(1), list(&["b"]));
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "a_combobox_stores_the_option_chosen_and_closes",
        a_combobox_stores_the_option_chosen_and_closes,
    ),
    (
        "a_combobox_is_chosen_from_with_the_keyboard",
        a_combobox_is_chosen_from_with_the_keyboard,
    ),
    (
        "the_search_box_narrows_the_options",
        the_search_box_narrows_the_options,
    ),
    (
        "a_select_with_multiple_ticks_and_clears_options_in_the_order_chosen",
        a_select_with_multiple_ticks_and_clears_options_in_the_order_chosen,
    ),
    (
        "a_select_with_multiple_ticks_with_the_keyboard",
        a_select_with_multiple_ticks_with_the_keyboard,
    ),
    (
        "the_dropdowns_follow_the_state",
        the_dropdowns_follow_the_state,
    ),
    (
        "a_disabled_dropdown_does_not_open",
        a_disabled_dropdown_does_not_open,
    ),
    (
        "a_held_value_that_is_not_an_option_stays",
        a_held_value_that_is_not_an_option_stays,
    ),
    (
        "new_options_keep_what_is_still_there",
        new_options_keep_what_is_still_there,
    ),
    (
        "an_open_list_stays_open_and_lists_the_new_options",
        an_open_list_stays_open_and_lists_the_new_options,
    ),
    (
        "the_empty_text_shows_when_the_search_matches_nothing",
        the_empty_text_shows_when_the_search_matches_nothing,
    ),
    (
        "a_required_dropdown_stops_the_submit_until_something_is_chosen",
        a_required_dropdown_stops_the_submit_until_something_is_chosen,
    ),
    (
        "a_reset_puts_the_declared_lists_back",
        a_reset_puts_the_declared_lists_back,
    ),
    (
        "a_dropdown_in_a_row_writes_to_that_row",
        a_dropdown_in_a_row_writes_to_that_row,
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
