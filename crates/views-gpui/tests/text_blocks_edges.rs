// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The edges of blocks of text with structure: HTML in Markdown that tries to pass as markup
//! or hides Markdown in a block, nested pressable items, items made by loops, a list cut at
//! the list limit, and a formula inside a sentence when it is selected and read.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

#[path = "layout_support/mod.rs"]
mod layout_support;

use std::{cell::RefCell, rc::Rc};

use layout_support::{Shown, check_codes, run};
use ui::{ElementId, Role, base::TextSelection, point, px, test::TestQueryExt};
use views_expr::Value;
use views_gpui::{Host, HostError, ViewPane};
use views_ir::Limits;
use views_runtime::{Frame, MemoryStore};

/// A host that writes down the pictures it is asked for.
#[derive(Default)]
struct Pictures(RefCell<Vec<String>>);

impl Host for Pictures {
    fn image(&self, asset: &str) -> Result<std::sync::Arc<[u8]>, HostError> {
        self.0.borrow_mut().push(asset.to_string());
        views_gpui::fixtures::host().image(asset)
    }
}

fn open_with(src: &str, host: Rc<Pictures>, limits: Limits) -> Shown {
    let src = src.to_string();
    Shown::with(
        move || ViewPane::with_host(&src, host, MemoryStore::handle(), limits),
        720.,
        700.,
    )
}

/// A Markdown body in a view: `body` is written as an expression string.
fn markdown(body: &str) -> String {
    format!("<View version=\"0.1\"><Markdown>{{\"{body}\"}}</Markdown></View>")
}

/// All the text a drag across the whole window selects.
fn all_text(s: &mut Shown) -> String {
    s.drag(point(px(2.), px(2.)), point(px(718.), px(698.)));
    s.frames();
    s.cx.update_window(s.h, |_, window, cx| {
        TextSelection::selected_text(window, cx)
    })
    .expect("window")
}

fn roles(s: &mut Shown, name: &str) -> Vec<Option<Role>> {
    s.cx.update_window(s.h, |_, window, _| {
        (window.find_all_by_label(name).iter())
            .map(|e| e.role())
            .collect()
    })
    .expect("window")
}

fn part(s: &mut Shown, part: &str, tag: &str, nth: usize) -> ElementId {
    let id = s.node(tag, nth);
    let ElementId::Name(name) = s.eid_of(id, &Frame::root()) else {
        panic!("an element id by name")
    };
    ElementId::Name(name.replacen('v', part, 1).into())
}

/// Given tags whose attributes hold backticks that pair with ones outside them, when drawn,
/// then no tag is read as markup: every tag is drawn as the text it is written as.
fn tags_behind_backticks_stay_text() {
    let body = "<s x='`'>`<s x='`'>`<s x='`'>`<s x='`'>`<b x='``'>bold</b>`";
    let mut s = open_with(&markdown(body), Rc::default(), Limits::default());
    let text = all_text(&mut s);
    assert!(text.contains("<b x='``'>bold</b>"), "{text:?}");
    assert!(text.contains("<s x='`'>"), "{text:?}");
}

/// Given Markdown inside blocks of HTML, when drawn, then each block is shown as written:
/// its `#` line is no heading, its picture is never asked for and its fence is no code block.
fn a_block_of_html_is_shown_as_written() {
    let body =
        "<div>\\n# Title\\n```\\ncode\\n```\\n</div>\\n\\n<pre>\\n![x](harbour)\\n\\n</pre>\\n";
    let host = Rc::new(Pictures::default());
    let mut s = open_with(&markdown(body), host.clone(), Limits::default());
    assert!(host.0.borrow().is_empty(), "{:?}", host.0.borrow());
    let headings =
        s.cx.update_window(s.h, |_, window, _| {
            window.find_all_by_role(Role::Heading).len()
        })
        .expect("window");
    assert_eq!(headings, 0);
    assert!(roles(&mut s, "Code").is_empty(), "no code block");
}

const NESTED: &str = r#"<View version="0.1" local={{ outer: 0, inner: 0, row: 0 }}>
  <List>
    <Item onClick={set(local.outer, local.outer + 1)}>Outer
      <List><Item onClick={set(local.inner, local.inner + 1)}>Inner</Item></List>
    </Item>
    <Item onClick={set(local.row, local.row + 1)}>Snippet<Code>let x = 1;</Code></Item>
  </List>
</View>"#;

/// Given an item that can be pressed inside another, when the inner one is pressed, then
/// only its actions run; and a code block's wrap button inside a pressable item runs only
/// itself.
fn a_press_is_the_innermost_part_alone() {
    assert!(check_codes(NESTED).is_empty(), "{:?}", check_codes(NESTED));
    let mut s = Shown::open(NESTED, 720., 500.);
    let inner = part(&mut s, "press", "Item", 1);
    s.click(inner);
    s.frames();
    assert_eq!(s.get(&["local", "inner"]), Value::Num(1.0));
    assert_eq!(s.get(&["local", "outer"]), Value::Num(0.0));
    let wrap =
        s.cx.update_window(s.h, |_, window, _| {
            window
                .find_by_label("Wrap long lines, off")
                .bounds()
                .center()
        })
        .expect("window");
    s.drag(wrap, wrap);
    s.frames();
    assert!(!roles(&mut s, "Wrap long lines, on").is_empty());
    assert_eq!(s.get(&["local", "row"]), Value::Num(0.0));
}

/// Given a pressable item, when drawn, then its content is a button named by its text inside
/// the list item, and it takes the keyboard focus.
fn a_pressable_item_is_a_named_button() {
    let mut s = Shown::open(NESTED, 720., 500.);
    assert!(roles(&mut s, "Inner").contains(&Some(Role::Button)));
    assert!(roles(&mut s, "Outer").contains(&Some(Role::Button)));
    let inner = part(&mut s, "press", "Item", 1);
    let mut focused = None;
    for _ in 0..6 {
        s.window(|w, cx| w.focus_next(cx));
        s.frames();
        focused = s.snap(inner.clone()).and_then(|e| e.focused());
        if focused == Some(true) {
            break;
        }
    }
    assert_eq!(focused, Some(true), "the inner item takes the focus");
    s.press("enter");
    assert_eq!(s.get(&["local", "inner"]), Value::Num(1.0));
    assert_eq!(s.get(&["local", "outer"]), Value::Num(0.0));
}

const LOOPED: &str = r#"<View version="0.1" local={{ steps: ["Wash", "Chop", "Cook"], more: true }}>
  <List ordered>
    <For each={local.steps}><Item>{item}</Item></For>
    <If when={local.more}><Item>Serve</Item></If>
  </List>
</View>"#;

/// Given items made by `For` and `If` inside a list, when drawn, then each is an item of the
/// list with its loop's item in scope.
fn items_made_by_loops_are_items() {
    assert!(check_codes(LOOPED).is_empty(), "{:?}", check_codes(LOOPED));
    let mut s = Shown::open(LOOPED, 720., 500.);
    let rows =
        s.cx.update_window(s.h, |_, window, _| {
            window.find_all_by_role(Role::ListItem).len()
        })
        .expect("window");
    assert_eq!(rows, 4);
    assert_eq!(
        s.shown("List", 0).as_deref(),
        Some("Wash\nChop\nCook\nServe")
    );
}

/// Given a reversed list whose loops make more items than the list limit, when drawn, then it
/// is cut with a note that counts the whole list (the numbers are in `lists.rs`'s tests).
fn a_cut_list_counts_its_whole_length() {
    let src = r#"<View version="0.1"><List ordered reversed>
      <For each={[1, 2, 3]}><Item>{item}</Item></For>
      <For each={[4, 5, 6]}><Item>{item}</Item></For>
    </List></View>"#;
    let mut limits = Limits::default();
    limits.max_list = 3;
    let mut s = open_with(src, Rc::default(), limits);
    let rows =
        s.cx.update_window(s.h, |_, window, _| {
            window.find_all_by_role(Role::ListItem).len()
        })
        .expect("window");
    assert_eq!(rows, 3, "{:?} {:?}", s.shown("List", 0), s.codes());
    assert_eq!(
        s.shown("List", 0).as_deref(),
        Some("Showing the first 3 of 6.")
    );
}

/// Text beside written items is not drawn, and says so; items in a loop are in place.
fn what_stands_beside_items_is_flagged() {
    let stray = "<View version=\"0.1\"><List><Item>a</Item><Text>b</Text></List></View>";
    assert!(check_codes(stray).contains(&"invalid-child".into()));
    let looped =
        "<View version=\"0.1\"><List><For each={[1]}><Item>{item}</Item></For></List></View>";
    assert!(check_codes(looped).is_empty(), "{:?}", check_codes(looped));
}

/// Given a formula inside a sentence, when the sentence is selected, then the copy reads the
/// formula in words in its place; and the sentence is read the same way.
fn a_formula_copies_and_reads_in_words() {
    let src = r#"<View version="0.1"><Text>Energy is <Math tex="E = mc^2" /> here.</Text></View>"#;
    let mut s = Shown::open(src, 720., 300.);
    let said = "Energy is E equals m c squared here.";
    assert_eq!(all_text(&mut s), said);
    assert!(roles(&mut s, said).contains(&Some(Role::Paragraph)));
}

fn main() {
    run(
        "text_blocks_edges",
        &[
            (
                "tags_behind_backticks_stay_text",
                tags_behind_backticks_stay_text,
            ),
            (
                "a_block_of_html_is_shown_as_written",
                a_block_of_html_is_shown_as_written,
            ),
            (
                "a_press_is_the_innermost_part_alone",
                a_press_is_the_innermost_part_alone,
            ),
            (
                "a_pressable_item_is_a_named_button",
                a_pressable_item_is_a_named_button,
            ),
            (
                "items_made_by_loops_are_items",
                items_made_by_loops_are_items,
            ),
            (
                "a_cut_list_counts_its_whole_length",
                a_cut_list_counts_its_whole_length,
            ),
            (
                "what_stands_beside_items_is_flagged",
                what_stands_beside_items_is_flagged,
            ),
            (
                "a_formula_copies_and_reads_in_words",
                a_formula_copies_and_reads_in_words,
            ),
        ],
    );
}
