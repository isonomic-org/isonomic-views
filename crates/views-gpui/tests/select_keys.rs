// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless tests for the text of a view by keyboard and through copy: links in a sentence
//! take the focus, select all, copying table rows, and a press on a button that keeps the
//! selection.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

#[path = "layout_support/mod.rs"]
mod layout_support;

use layout_support::{Shown, run};
use ui::{
    ClipboardItem,
    base::{TextSelection, input::Copy},
    point, px,
};
use views_expr::Value;

const LINKS: &str = r#"<View version="0.1" local={{ n: 0, m: 0 }}>
  <Button onClick={set(local.m, local.m + 1)}>First</Button>
  <Text>Read <Link onClick={set(local.n, local.n + 1)}>the terms</Link> and <Link onClick={set(local.n, local.n + 10)}>the notes</Link>.</Text>
  <Button>Last</Button>
</View>"#;

fn num(s: &mut Shown, name: &str) -> Value {
    s.get(&["local", name])
}

fn focused_link(s: &mut Shown) -> Option<views_ir::NodeId> {
    let pane = s.pane.clone();
    let mut out = None;
    s.window(|w, cx| out = pane.read(cx).focused_link(w));
    out
}

fn ring(s: &mut Shown) -> bool {
    let pane = s.pane.clone();
    s.cx.update(|cx| pane.read(cx).link_ring_shown())
}

fn selected(s: &mut Shown) -> String {
    let mut out = String::new();
    s.window(|w, cx| out = TextSelection::selected_text(w, cx));
    out
}

fn copied(s: &mut Shown) -> Option<String> {
    s.cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string("before".into())));
    s.window(|w, cx| w.dispatch_action(Box::new(Copy), cx));
    s.cx.update(|cx| cx.read_from_clipboard().and_then(|c| c.text()))
}

fn focus_view(s: &mut Shown) {
    let pane = s.pane.clone();
    s.window(|w, cx| pane.update(cx, |p, cx| p.focus_view(w, cx)));
}

fn links_take_the_focus_in_order_and_enter_follows() {
    let mut s = Shown::open(LINKS, 600., 400.);
    let links = s.nodes("Link");
    focus_view(&mut s);
    s.press("tab");
    assert_eq!(focused_link(&mut s), None, "the first button comes first");
    s.press("tab");
    assert_eq!(focused_link(&mut s), Some(links[0]));
    assert!(ring(&mut s), "the focused link shows its ring");
    s.press("enter");
    assert_eq!(num(&mut s, "n"), Value::Num(1.0));
    assert_eq!(num(&mut s, "m"), Value::Num(0.0));
    s.press("tab");
    assert_eq!(focused_link(&mut s), Some(links[1]));
    s.press("enter");
    assert_eq!(num(&mut s, "n"), Value::Num(11.0));
    s.press("tab");
    assert_eq!(focused_link(&mut s), None, "the last button comes after");
    assert!(!ring(&mut s));
    s.press("shift-tab");
    assert_eq!(focused_link(&mut s), Some(links[1]), "back again");
}

const TABLE: &str = r#"<View version="0.1" shared={{ items: [
  {name: "Pear", price: 3, note: "ripe"},
  {name: "Fig", price: 7, note: ""}
] }}>
  <Text>Before</Text>
  <Table rows={shared.items}>
    <Column key="name" label="Name" />
    <Column key="price" label="Price" />
    <Column key="note" label="Note" />
  </Table>
  <Text>After</Text>
</View>"#;

fn copying_table_rows_puts_tabs_between_cells() {
    let mut s = Shown::open(TABLE, 600., 400.);
    s.drag(point(px(2.), px(2.)), point(px(598.), px(398.)));
    let lines = selected(&mut s);
    assert!(
        lines.contains("Pear\n3"),
        "the window joins by lines: {lines:?}"
    );
    assert_eq!(
        copied(&mut s).as_deref(),
        Some("Before\nName\tPrice\tNote\nPear\t3\tripe\nFig\t7\nAfter")
    );
    // Only text outside a table: the window's own copy, unchanged.
    let mut s = Shown::open(LINKS, 600., 400.);
    s.drag(point(px(2.), px(2.)), point(px(598.), px(398.)));
    let all = selected(&mut s);
    assert_eq!(copied(&mut s), Some(all.trim().to_string()));
}

const ALL: &str = r#"<View version="0.1" local={{ n: 0, q: "typed" }}>
  <Heading>Notes</Heading>
  <Text>One line</Text>
  <Text class="select-none">Not this</Text>
  <TextField label="Find" bind={local.q} />
  <Button onClick={set(local.n, local.n + 1)}>Go</Button>
</View>"#;

/// The platform's select-all shortcut, as the view reads it.
const SELECT_ALL: &str = if cfg!(target_os = "macos") {
    "cmd-a"
} else {
    "ctrl-a"
};

fn select_all_selects_the_text_of_the_view() {
    let mut s = Shown::open(ALL, 600., 400.);
    focus_view(&mut s);
    s.press(SELECT_ALL);
    assert_eq!(selected(&mut s), "Notes\nOne line");
    assert_eq!(copied(&mut s).as_deref(), Some("Notes\nOne line"));
    // A press on blank space clears it.
    let blank = point(px(590.), px(390.));
    s.drag(blank, blank);
    assert_eq!(selected(&mut s), "");
    // In a field, select all is the field's.
    let (pane, id) = (s.pane.clone(), s.node("TextField", 0));
    s.window(move |w, cx| {
        let input = pane.read(cx).input(id).expect("input");
        input.update(cx, |st, cx| st.focus(w, cx));
    });
    s.press(SELECT_ALL);
    assert_eq!(selected(&mut s), "");
}

fn a_button_press_keeps_the_selection() {
    let mut s = Shown::open(ALL, 600., 400.);
    s.drag(point(px(2.), px(2.)), point(px(598.), px(60.)));
    let before = selected(&mut s);
    assert!(before.starts_with("Notes"), "selected {before:?}");
    let button = s.eid("Button", 0);
    s.click(button);
    assert_eq!(s.get(&["local", "n"]), Value::Num(1.0), "the button acted");
    assert_eq!(selected(&mut s), before, "and the selection stayed");
}

fn main() {
    run(
        file!(),
        &[
            (
                "links_take_the_focus_in_order_and_enter_follows",
                links_take_the_focus_in_order_and_enter_follows,
            ),
            (
                "copying_table_rows_puts_tabs_between_cells",
                copying_table_rows_puts_tabs_between_cells,
            ),
            (
                "select_all_selects_the_text_of_the_view",
                select_all_selects_the_text_of_the_view,
            ),
            (
                "a_button_press_keeps_the_selection",
                a_button_press_keeps_the_selection,
            ),
        ],
    );
}
