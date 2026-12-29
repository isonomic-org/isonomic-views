// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Blocks of text with structure: a `Code` block and the code blocks of a `Markdown` body,
//! which are drawn by one renderer and copy through the host; HTML in Markdown, shown as
//! text; lists written as `Item`s, nested and numbered; and a formula inside a sentence.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

#[path = "layout_support/mod.rs"]
mod layout_support;

use std::{cell::RefCell, rc::Rc};

use layout_support::{Shown, check_codes, run};
use ui::{ElementId, Role, test::TestQueryExt};
use views_gpui::{Host, HostError, ViewPane};
use views_ir::Limits;
use views_runtime::MemoryStore;

/// A host that allows the clipboard, or not, and writes down what was copied.
#[derive(Default)]
struct Clip {
    allow: bool,
    copied: RefCell<Vec<String>>,
    images: RefCell<Vec<String>>,
}

impl Host for Clip {
    fn copy(&self, text: &str) -> Result<(), HostError> {
        self.copied.borrow_mut().push(text.to_string());
        if self.allow {
            Ok(())
        } else {
            Err(HostError::Denied("copying to the clipboard".into()))
        }
    }

    fn image(&self, asset: &str) -> Result<std::sync::Arc<[u8]>, HostError> {
        self.images.borrow_mut().push(asset.to_string());
        views_gpui::fixtures::host().image(asset)
    }
}

fn open_with(src: &str, host: Rc<Clip>) -> Shown {
    let src = src.to_string();
    Shown::with(
        move || ViewPane::with_host(&src, host, MemoryStore::handle(), Limits::default()),
        720.,
        700.,
    )
}

/// The roles of the elements named `name`.
fn roles(s: &mut Shown, name: &str) -> Vec<Option<Role>> {
    s.cx.update_window(s.h, |_, window, _| {
        (window.find_all_by_label(name).iter())
            .map(|e| e.role())
            .collect()
    })
    .expect("window")
}

fn named(s: &mut Shown, name: &str) -> bool {
    !roles(s, name).is_empty()
}

fn clipboard(s: &mut Shown) -> Option<String> {
    s.cx.update(|cx| cx.read_from_clipboard().and_then(|c| c.text()))
}

fn press_by_label(s: &mut Shown, name: &str) {
    let at =
        s.cx.update_window(s.h, |_, window, _| {
            window.find_by_label(name).bounds().center()
        })
        .expect("window");
    s.drag(at, at);
    s.frames();
}

const CODE: &str = "<View version=\"0.1\"><Code lang=\"rust\" lineNumbers>fn main() {\n\tlet x = 1;\n}</Code></View>";

/// Given a `Code` in a language, when drawn, then it is a region named by its language, with
/// a copy button and a wrap switch that say what they do.
fn a_code_block_is_a_named_region_with_labelled_buttons() {
    let mut s = Shown::open(CODE, 720., 400.);
    assert!(roles(&mut s, "rust code").contains(&Some(Role::Region)));
    assert!(named(&mut s, "Copy rust code"));
    assert!(named(&mut s, "Wrap long lines, off"));
    assert!(check_codes(CODE).is_empty(), "{:?}", check_codes(CODE));
}

/// Given a host that allows the clipboard, when the copy button is pressed, then the code as
/// written, its tab included, is asked of the host and put on the clipboard.
fn the_copy_button_copies_through_the_host() {
    let host = Rc::new(Clip {
        allow: true,
        ..Clip::default()
    });
    let mut s = open_with(CODE, host.clone());
    press_by_label(&mut s, "Copy rust code");
    let code = "fn main() {\n\tlet x = 1;\n}";
    assert_eq!(host.copied.borrow().as_slice(), [code]);
    assert_eq!(clipboard(&mut s).as_deref(), Some(code));
}

/// Given a host that denies the clipboard, when the copy button is pressed, then the host is
/// asked and the clipboard is left as it was.
fn a_denied_copy_leaves_the_clipboard() {
    let host = Rc::new(Clip::default());
    let mut s = open_with(CODE, host.clone());
    s.cx.update(|cx| cx.write_to_clipboard(ui::ClipboardItem::new_string("before".into())));
    press_by_label(&mut s, "Copy rust code");
    assert_eq!(host.copied.borrow().len(), 1);
    assert_eq!(clipboard(&mut s).as_deref(), Some("before"));
}

/// Given a code block, when its wrap switch is pressed, then it says long lines now wrap.
fn the_wrap_switch_turns_wrapping_on() {
    let mut s = Shown::open(CODE, 720., 400.);
    press_by_label(&mut s, "Wrap long lines, off");
    assert!(named(&mut s, "Wrap long lines, on"));
}

/// Given a Markdown body with a fenced block, when drawn, then the block is drawn by the
/// same renderer as `Code`: a region named by its language with the same copy button, which
/// copies the fence's code through the host.
fn a_markdown_fence_is_drawn_as_code() {
    let src = "<View version=\"0.1\"><Markdown>{\"Run:\\n\\n```python\\nprint(1)\\n```\\n\"}</Markdown></View>";
    let host = Rc::new(Clip {
        allow: true,
        ..Clip::default()
    });
    let mut s = open_with(src, host.clone());
    assert!(roles(&mut s, "python code").contains(&Some(Role::Region)));
    press_by_label(&mut s, "Copy python code");
    assert_eq!(host.copied.borrow().as_slice(), ["print(1)"]);
}

/// Given HTML inside Markdown, block and inline, when drawn by a host that has the picture
/// it names, then no element of it is drawn: the picture is not even asked for, and the body
/// reads as written.
fn html_in_markdown_is_text() {
    let body =
        "<b>bold</b> and <img src='harbour' alt='Harbour'>\\n\\n<div><script>x()</script></div>\\n";
    let src = format!("<View version=\"0.1\"><Markdown>{{\"{body}\"}}</Markdown></View>");
    let host = Rc::new(Clip::default());
    let mut s = open_with(&src, host.clone());
    assert!(
        host.images.borrow().is_empty(),
        "{:?}",
        host.images.borrow()
    );
    assert!(!named(&mut s, "Harbour"), "the picture is not drawn");
    assert_eq!(
        s.shown("Markdown", 0).as_deref(),
        Some(body.replace("\\n", "\n").trim_end())
    );
}

const STEPS: &str = r#"<View version="0.1" local={{ n: 0 }}>
  <List ordered start={9}>
    <Item>Mix<List ordered><Item><Strong>flour</Strong></Item><Item>water</Item></List></Item>
    <Item trailing="5 min" onClick={set(local.n, local.n + 1)}>Bake</Item>
  </List>
</View>"#;

/// Given a list written as `Item`s with a nested list, when drawn, then it is a list whose
/// items say their position and the list's size, the nested list sits inside its item, and
/// the text of each item is its own.
fn written_items_are_a_list_with_positions() {
    assert!(check_codes(STEPS).is_empty(), "{:?}", check_codes(STEPS));
    let mut s = Shown::open(STEPS, 720., 400.);
    let lists =
        s.cx.update_window(s.h, |_, window, _| {
            window.find_all_by_role(Role::List).len()
        })
        .expect("window");
    assert_eq!(lists, 2, "the outer list and the nested one");
    let items =
        s.cx.update_window(s.h, |_, window, _| {
            (window.find_all_by_role(Role::ListItem).iter())
                .map(|e| e.bounds())
                .collect::<Vec<_>>()
        })
        .expect("window");
    assert_eq!(items.len(), 4);
    let outer = items[0];
    assert!(
        items[1].origin.x > outer.origin.x && items[1].origin.y >= outer.origin.y,
        "the nested items are inside the first item: {items:?}"
    );
    assert_eq!(s.shown("Item", 0).as_deref(), Some("Mix"));
    assert_eq!(s.shown("Item", 3).as_deref(), Some("Bake"));
}

/// Given an item with `onClick`, when it is clicked, then its actions run.
fn an_item_runs_its_on_click() {
    let mut s = Shown::open(STEPS, 720., 400.);
    let id = s.node("Item", 3);
    let row = s.eid_of_part("row", id);
    s.click(row);
    s.frames();
    assert_eq!(s.get(&["local", "n"]), views_expr::Value::Num(1.0));
}

/// A list needs `items` or `Item`s; with both, its `items` are ignored.
fn a_list_needs_items_or_written_items() {
    assert!(check_codes("<View version=\"0.1\"><List /></View>").contains(&"missing-prop".into()));
    let both = "<View version=\"0.1\"><List items={[1]}><Item>a</Item></List></View>";
    assert!(check_codes(both).contains(&"ignored-prop".into()));
    let outside = "<View version=\"0.1\"><Item>a</Item></View>";
    assert!(check_codes(outside).contains(&"misplaced".into()));
}

/// Given a formula inside a sentence, when drawn, then it is valid, and the sentence is read
/// with the formula in words in its place.
fn a_formula_sits_inside_a_sentence() {
    let src = r#"<View version="0.1"><Text>Energy is <Math tex="E = mc^2" /> here.</Text></View>"#;
    assert!(check_codes(src).is_empty(), "{:?}", check_codes(src));
    let mut s = Shown::open(src, 720., 300.);
    let words = "E equals m c squared";
    let said = format!("Energy is {words} here.");
    assert!(
        roles(&mut s, &said).contains(&Some(Role::Paragraph)),
        "{:?}",
        roles(&mut s, &said)
    );
    assert_eq!(
        s.shown("Text", 0).as_deref(),
        Some(format!("Energy is {words} here.").as_str())
    );
}

/// Given a formula on its own line, when the text scale doubles, then it is drawn twice as
/// tall. (One in a sentence is drawn at the size of the sentence's text.)
fn formulas_follow_the_text_scale() {
    let src = r#"<View version="0.1"><Math display tex="\frac{a}{b}" /></View>"#;
    let mut s = Shown::open(src, 720., 400.);
    let one = s.bounds("Math", 0).size.height;
    s.cx.update(|cx| views_gpui::set_text_scale(2.0, cx));
    s.frames();
    let two = s.bounds("Math", 0).size.height;
    s.cx.update(|cx| views_gpui::set_text_scale(1.0, cx));
    let ratio = two / one;
    assert!((1.8..2.2).contains(&ratio), "{one:?} then {two:?}");
}

/// The element id of a part of a node drawn outside loops.
trait Parts {
    fn eid_of_part(&mut self, part: &str, id: views_ir::NodeId) -> ElementId;
}

impl Parts for Shown {
    fn eid_of_part(&mut self, part: &str, id: views_ir::NodeId) -> ElementId {
        let whole = self.eid_of(id, &views_runtime::Frame::root());
        let ElementId::Name(name) = whole else {
            panic!("an element id by name")
        };
        ElementId::Name(name.replacen('v', part, 1).into())
    }
}

fn main() {
    run(
        "text_blocks",
        &[
            (
                "a_code_block_is_a_named_region_with_labelled_buttons",
                a_code_block_is_a_named_region_with_labelled_buttons,
            ),
            (
                "the_copy_button_copies_through_the_host",
                the_copy_button_copies_through_the_host,
            ),
            (
                "a_denied_copy_leaves_the_clipboard",
                a_denied_copy_leaves_the_clipboard,
            ),
            (
                "the_wrap_switch_turns_wrapping_on",
                the_wrap_switch_turns_wrapping_on,
            ),
            (
                "a_markdown_fence_is_drawn_as_code",
                a_markdown_fence_is_drawn_as_code,
            ),
            ("html_in_markdown_is_text", html_in_markdown_is_text),
            (
                "written_items_are_a_list_with_positions",
                written_items_are_a_list_with_positions,
            ),
            ("an_item_runs_its_on_click", an_item_runs_its_on_click),
            (
                "a_list_needs_items_or_written_items",
                a_list_needs_items_or_written_items,
            ),
            (
                "a_formula_sits_inside_a_sentence",
                a_formula_sits_inside_a_sentence,
            ),
            (
                "formulas_follow_the_text_scale",
                formulas_follow_the_text_scale,
            ),
        ],
    );
}
