// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for `TagInput`: Enter, a comma or leaving the field adds what is typed
//! as a tag, each tag's button takes it out again, `max` and `disabled` stop the list
//! growing, and the field takes part in a `Form` and a `For` like any other.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, ElementId, Entity, HeadlessAppContext, Role, WindowBounds,
    WindowOptions,
    assets::AllAssets,
    component::input::{InputEvent, InputState},
    px, size,
    test::{ElementSnapshot, TestQueryExt, TestWindowExt},
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, MemoryStore, REQUIRED_TEXT};

const SRC: &str = r#"<View version="0.1" local={{ tags: ["red"], few: ["a", "b"], off: ["x", "y"], n: 0, last: null }}>
  <TagInput bind={local.tags} label="Tags" placeholder="Add a tag" onChange={set(local.n, local.n + 1); set(local.last, event)} />
  <TagInput bind={local.few} label="Few" max={3} />
  <TagInput bind={local.off} label="Off" disabled onChange={set(local.n, local.n + 1)} />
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
        // The window has the keyboard, so a field the caret leaves is told so.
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

    fn input(&mut self, nth: usize) -> Entity<InputState> {
        let (pane, id) = (self.pane.clone(), self.node("TagInput", nth));
        self.cx.update(|cx| pane.read(cx).input(id).expect("input"))
    }

    /// Put the caret in the `nth` tag field.
    fn focus(&mut self, nth: usize) {
        let input = self.input(nth);
        self.window(move |window, cx| input.update(cx, |s, cx| s.focus(window, cx)));
    }

    /// Type into what has the focus.
    fn type_in(&mut self, text: &'static str) {
        self.window(|window, cx| window.input(text, cx));
    }

    fn key(&mut self, key: &'static str) {
        self.window(|window, cx| window.press(key, cx));
    }

    /// Type `text` in the `nth` tag field and press Enter.
    fn enter(&mut self, nth: usize, text: &'static str) {
        self.focus(nth);
        self.type_in(text);
        self.key("enter");
    }

    /// Replace what the `nth` field holds in one change, as pasting does.
    fn paste(&mut self, nth: usize, text: &'static str) {
        let input = self.input(nth);
        self.window(move |window, cx| {
            input.update(cx, |s, cx| {
                s.focus(window, cx);
                s.set_value(text, window, cx);
                cx.emit(InputEvent::Change);
            })
        });
    }

    /// Tell the `nth` field it has an event, as the field itself does.
    fn emit(&mut self, nth: usize, ev: InputEvent) {
        let input = self.input(nth);
        self.window(move |_, cx| input.update(cx, |_, cx| cx.emit(ev)));
    }

    /// What the reader has typed in the `nth` field and not yet made a tag.
    fn typed(&mut self, nth: usize) -> String {
        let input = self.input(nth);
        self.cx.update(|cx| input.read(cx).value().to_string())
    }

    /// Whether the `nth` field takes no typing.
    fn disabled(&mut self, nth: usize) -> bool {
        let input = self.input(nth);
        self.cx
            .update(|cx| input.read(cx).presentation().is_disabled())
    }

    /// The text boxes on screen, top to bottom.
    fn boxes(&mut self) -> Vec<ElementSnapshot> {
        self.window(|window, _| window.find_all_by_role(Role::TextInput))
    }

    /// How many buttons there are to take `tag` out.
    fn removers(&mut self, tag: &str) -> usize {
        let label = format!("Remove {tag}");
        self.window(|window, _| window.find_all_by_label(&label).len())
    }

    /// Press the button that takes `tag` out of the only list that has it.
    fn remove(&mut self, tag: &str) {
        let label = format!("Remove {tag}");
        let at = self.window(|window, _| window.find_by_label(&label).bounds().center());
        self.window(|window, cx| window.drag(at, at, cx));
    }

    /// How many rows of tags are on screen.
    fn chip_rows(&mut self) -> usize {
        self.window(|window, _| {
            let rows = window.elements().into_iter().filter(
                |e| matches!(e.path().last(), Some(ElementId::Name(n)) if n.starts_with("tags")),
            );
            rows.count()
        })
    }

    fn shown(&mut self, nth: usize) -> String {
        let (pane, id) = (self.pane.clone(), self.node("TagInput", nth));
        self.cx
            .update(|cx| pane.read(cx).shown(id).unwrap_or_default().to_string())
    }
}

fn list(items: &[&str]) -> Value {
    Value::list(items.iter().map(|s| Value::str(*s)).collect())
}

fn enter_adds_what_is_typed_as_a_tag() {
    let mut s = Shown::of(SRC);
    s.enter(0, "blue");
    assert_eq!(s.local("tags"), list(&["red", "blue"]));
    assert_eq!(
        (s.local("n"), s.local("last")),
        (Value::Num(1.0), list(&["red", "blue"]))
    );
    assert_eq!(s.typed(0), "");
    assert_eq!(s.shown(0), "red, blue");
    // Spaces around a tag are not part of it.
    s.enter(0, "  green ");
    assert_eq!(s.local("tags"), list(&["red", "blue", "green"]));
}

fn a_comma_adds_what_is_before_it_and_keeps_the_rest() {
    let mut s = Shown::of(SRC);
    s.paste(0, "green, te");
    assert_eq!(s.local("tags"), list(&["red", "green"]));
    assert_eq!(s.typed(0), "te");
    s.paste(0, "a,b,c");
    assert_eq!(s.local("tags"), list(&["red", "green", "a", "b"]));
    assert_eq!(s.typed(0), "c");
    // Typed one key at a time, the comma ends the tag too.
    s.paste(0, "");
    s.type_in("blue,");
    assert_eq!(s.local("tags"), list(&["red", "green", "a", "b", "blue"]));
    assert_eq!(s.typed(0), "");
    assert_eq!(s.local("n"), Value::Num(3.0));
}

fn a_tag_that_is_there_or_blank_is_not_added() {
    let mut s = Shown::of(SRC);
    s.enter(0, "red");
    assert_eq!(s.local("tags"), list(&["red"]));
    assert_eq!(s.typed(0), "", "the box is cleared all the same");
    s.paste(0, " , ,red,");
    assert_eq!(s.local("tags"), list(&["red"]));
    s.paste(0, "");
    s.enter(0, "   ");
    assert_eq!(s.local("tags"), list(&["red"]));
    assert_eq!(s.local("n"), Value::Num(0.0));
}

fn leaving_the_field_adds_what_is_typed() {
    let mut s = Shown::of(SRC);
    s.focus(0);
    s.type_in("blue");
    assert_eq!(s.local("tags"), list(&["red"]));
    s.key("tab");
    assert_eq!(s.local("tags"), list(&["red", "blue"]));
    assert_eq!(s.typed(0), "");
    s.focus(0);
    s.type_in("green");
    s.focus(1);
    assert_eq!(s.local("tags"), list(&["red", "blue", "green"]));
    // Leaving with nothing typed changes nothing.
    s.focus(0);
    s.focus(1);
    assert_eq!(s.local("n"), Value::Num(2.0));
    assert_eq!(s.local("few"), list(&["a", "b"]));
}

fn a_full_list_takes_no_more() {
    let mut s = Shown::of(SRC);
    assert!(!s.disabled(1));
    s.enter(1, "c");
    assert_eq!(s.local("few"), list(&["a", "b", "c"]));
    assert!(s.disabled(1), "the field is full");
    s.paste(1, "d,e,");
    s.emit(
        1,
        InputEvent::PressEnter {
            secondary: false,
            shift: false,
        },
    );
    assert_eq!(s.local("few"), list(&["a", "b", "c"]));
    // Taking one out makes room again.
    s.remove("c");
    assert_eq!(s.local("few"), list(&["a", "b"]));
    assert!(!s.disabled(1));
    s.enter(1, "d");
    assert_eq!(s.local("few"), list(&["a", "b", "d"]));
}

fn the_remove_button_takes_a_tag_out() {
    let mut s = Shown::of(SRC);
    s.enter(0, "blue");
    assert_eq!((s.removers("red"), s.removers("blue")), (1, 1));
    s.remove("red");
    assert_eq!(s.local("tags"), list(&["blue"]));
    assert_eq!(
        (s.local("n"), s.local("last")),
        (Value::Num(2.0), list(&["blue"]))
    );
    assert_eq!(s.removers("red"), 0);
    s.remove("blue");
    assert_eq!(s.local("tags"), list(&[]));
    assert_eq!(s.local("last"), list(&[]));
    assert_eq!(s.shown(0), "");
}

fn a_disabled_field_shows_its_tags_and_takes_nothing() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown(2), "x, y");
    // Rows of chips for the first three fields; no buttons in the disabled one.
    assert_eq!(s.chip_rows(), 3);
    assert_eq!((s.removers("x"), s.removers("y")), (0, 0));
    assert!(s.disabled(2));
    s.enter(2, "z");
    s.paste(2, "z");
    s.emit(
        2,
        InputEvent::PressEnter {
            secondary: false,
            shift: false,
        },
    );
    s.emit(2, InputEvent::Blur);
    s.paste(2, "z,w,");
    assert_eq!(s.local("off"), list(&["x", "y"]));
    assert_eq!(s.local("n"), Value::Num(0.0));
}

const FORM: &str = r#"<View version="0.1" local={{ t: [], u: ["keep"], sent: 0 }}>
  <Form onSubmit={set(local.sent, local.sent + 1)}>
    <TagInput bind={local.t} label="T" required />
    <TagInput bind={local.u} label="U" />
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

    fn error(&mut self, nth: usize) -> Option<String> {
        let (pane, id) = (self.pane.clone(), self.node("TagInput", nth));
        self.cx
            .update(|cx| pane.read(cx).field(id).and_then(|n| n.error.clone()))
    }
}

fn enter_with_nothing_typed_submits_the_form() {
    let mut s = Shown::of(FORM);
    // An empty required list stops the submit.
    s.focus(1);
    s.key("enter");
    assert_eq!(s.local("sent"), Value::Num(0.0));
    assert_eq!(s.error(0).as_deref(), Some(REQUIRED_TEXT));
    // Enter on typed text adds a tag and does not submit.
    s.enter(0, "a");
    assert_eq!(s.local("t"), list(&["a"]));
    assert_eq!(s.error(0), None);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    s.key("enter");
    assert_eq!(s.local("sent"), Value::Num(1.0));
}

fn a_reset_puts_the_declared_lists_back() {
    let mut s = Shown::of(FORM);
    s.enter(0, "a");
    s.enter(1, "more");
    s.remove("keep");
    assert_eq!(s.local("u"), list(&["more"]));
    s.press_button(0);
    assert_eq!((s.local("t"), s.local("u")), (list(&[]), list(&["keep"])));
    assert_eq!(s.removers("keep"), 1);
    assert_eq!(s.removers("a"), 0);
}

fn a_field_in_a_row_writes_to_that_row() {
    const ROWS: &str = r#"<View version="0.1" local={{ rows: [{tags: ["a"]}, {tags: []}] }}>
  <For each={local.rows} as="item">
    <TagInput bind={item.tags} />
  </For>
</View>"#;
    let mut s = Shown::of(ROWS);
    let second = s.boxes()[1].bounds().center();
    s.window(|window, cx| window.drag(second, second, cx));
    s.type_in("b");
    s.key("enter");
    let rows = s.local("rows");
    let tags = |i: usize| rows.as_list().expect("rows")[i].field("tags");
    assert_eq!(tags(0), list(&["a"]));
    assert_eq!(tags(1), list(&["b"]));
    // The button in the first row takes from the first row only.
    s.remove("a");
    let rows = s.local("rows");
    let tags = |i: usize| rows.as_list().expect("rows")[i].field("tags");
    assert_eq!((tags(0), tags(1)), (list(&[]), list(&["b"])));
}

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    (
        "enter_adds_what_is_typed_as_a_tag",
        enter_adds_what_is_typed_as_a_tag,
    ),
    (
        "a_comma_adds_what_is_before_it_and_keeps_the_rest",
        a_comma_adds_what_is_before_it_and_keeps_the_rest,
    ),
    (
        "a_tag_that_is_there_or_blank_is_not_added",
        a_tag_that_is_there_or_blank_is_not_added,
    ),
    (
        "leaving_the_field_adds_what_is_typed",
        leaving_the_field_adds_what_is_typed,
    ),
    ("a_full_list_takes_no_more", a_full_list_takes_no_more),
    (
        "the_remove_button_takes_a_tag_out",
        the_remove_button_takes_a_tag_out,
    ),
    (
        "a_disabled_field_shows_its_tags_and_takes_nothing",
        a_disabled_field_shows_its_tags_and_takes_nothing,
    ),
    (
        "enter_with_nothing_typed_submits_the_form",
        enter_with_nothing_typed_submits_the_form,
    ),
    (
        "a_reset_puts_the_declared_lists_back",
        a_reset_puts_the_declared_lists_back,
    ),
    (
        "a_field_in_a_row_writes_to_that_row",
        a_field_in_a_row_writes_to_that_row,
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
