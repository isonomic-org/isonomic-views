// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Pagination`, `Steps`, `Breadcrumb`, `Tree`, `Facts` and `Sources` with `Cite`, in a
//! hidden window: what each shows, and what a press stores, runs or opens.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::{ElementId, test::TestWindowExt};
use views_expr::Value;

const SRC: &str = r#"<View version="0.1" local={{ page: 2, step: 2, file: null, files: [], crumb: null, moved: 0 }}>
  <Pagination bind={local.page} total={12} label="Orders" onChange={set(local.moved, event)} />
  <Pagination bind={local.page} total={1} />
  <Steps bind={local.step} clickable steps={["Cart", {title: "Address", description: "Where it goes"}, {title: "Pay", state: "error"}, "Done"]} />
  <Steps bind={local.step} steps={["One", "Two"]} />
  <Breadcrumb items={[{label: "Home", to: "page:home"}, "A", "B", "C", "Here"]} />
  <Breadcrumb items={["Home", "Here"]} onSelect={set(local.crumb, event)} />
  <Tree bind={local.file} open={["src"]} items={[{id: "src", label: "src", children: ["main.rs", "lib.rs"]}, "README.md"]} onSelect={set(local.moved, 9)} />
  <Tree bind={local.files} multiple items={["a", "b"]} />
  <Facts items={[{label: "Size", value: 3}, {label: "Empty", value: ""}]}>
    <Fact label="Kind" value="box" />
    <Fact label="Note" value={null} />
    <Fact label="Status"><Badge>Paid</Badge></Fact>
  </Facts>
  <Text>Rose<Cite source="b" /> and fell<Cite source="a" />.</Text>
  <Sources items={[{id: "a", title: "Alpha", to: "doc:a"}, {id: "b", title: "Beta", to: "doc:b"}]} />
</View>"#;

fn num(n: f64) -> Value {
    Value::Num(n)
}

fn pagination_shows_the_page_and_moves() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown("Pagination", 0), "Page 2 of 12");
    assert_eq!(s.shown("Pagination", 1), "Page 1 of 1");
    s.press_part("Pagination", 0, "next");
    s.frames();
    assert_eq!(s.local("page"), num(3.0));
    assert_eq!(s.local("moved"), num(3.0));
    s.press_part("Pagination", 0, "prev");
    s.frames();
    assert_eq!(s.local("page"), num(2.0));
}

fn a_bound_page_past_the_total_is_held_to_it() {
    let mut s = Shown::of(SRC);
    s.set("local.page", num(40.0));
    s.frames();
    assert_eq!(s.shown("Pagination", 0), "Page 12 of 12");
    assert_eq!(s.shown("Pagination", 1), "Page 1 of 1");
    assert_eq!(s.local("page"), num(40.0));
}

fn steps_mark_done_current_failed_and_to_come() {
    let mut s = Shown::of(SRC);
    assert_eq!(
        s.shown("Steps", 0),
        "Cart, done\nAddress, current step\nPay, failed\nDone"
    );
    assert_eq!(s.shown("Steps", 1), "One, done\nTwo, current step");
}

fn a_clickable_step_becomes_current() {
    let mut s = Shown::of(SRC);
    let eid = s.eid("Steps", 0);
    let trigger: ElementId = ("trigger", 3usize).into();
    s.window(move |w, cx| w.within(eid).click(trigger, cx));
    s.frames();
    assert_eq!(s.local("step"), num(4.0));
}

fn a_long_breadcrumb_folds_and_opens() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown("Breadcrumb", 0), "Home / A / B / C / Here");
    let id = s.node("Breadcrumb", 0);
    s.update(|p, cx| p.press_crumb(id, Some(0), cx));
    s.frames();
    let opened = s.host.as_ref().expect("host").opened.borrow().clone();
    assert!(opened.iter().any(|o| o.contains("page:home")), "{opened:?}");
    let folded = s.bounds("Breadcrumb", 0);
    s.update(|p, cx| p.press_crumb(id, None, cx));
    s.frames();
    assert!(s.bounds("Breadcrumb", 0).size.width > folded.size.width);
}

fn a_breadcrumb_item_runs_on_select_with_the_item() {
    let mut s = Shown::of(SRC);
    let id = s.node("Breadcrumb", 1);
    s.update(|p, cx| p.press_crumb(id, Some(0), cx));
    s.frames();
    assert_eq!(s.local("crumb"), Value::str("Home"));
}

fn a_tree_row_is_selected_and_runs_on_select() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown("Tree", 0), "src\nmain.rs\nlib.rs\nREADME.md");
    let eid = s.eid("Tree", 0);
    let row: ElementId = ("row", 1usize).into();
    s.window(move |w, cx| w.within(eid).click(row, cx));
    s.frames();
    assert_eq!(s.local("file"), Value::str("src/main.rs"));
    assert_eq!(s.local("moved"), num(9.0));
}

fn a_tree_that_takes_several_adds_and_takes_out() {
    let mut s = Shown::of(SRC);
    let eid = s.eid("Tree", 1);
    for _ in 0..2 {
        let row: ElementId = ("row", 1usize).into();
        let e = eid.clone();
        s.window(move |w, cx| w.within(e).click(row, cx));
        s.frames();
    }
    let row: ElementId = ("row", 0usize).into();
    s.window(move |w, cx| w.within(eid).click(row, cx));
    s.frames();
    assert_eq!(s.local("files"), Value::list(vec![Value::str("a")]));
}

fn facts_show_values_and_dashes() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown("Facts", 0), "Size: 3\nEmpty: \u{2014}");
    assert_eq!(s.shown("Fact", 0), "Kind: box");
    assert_eq!(s.shown("Fact", 1), "Note: \u{2014}");
    assert_eq!(s.shown("Fact", 2), "Status: ");
    assert_eq!(s.shown("Badge", 0), "Paid");
}

fn sources_are_numbered_by_first_citation() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.shown("Text", 0), "Rose[1] and fell[2].");
    assert_eq!(s.shown("Sources", 0), "1. Beta\n2. Alpha");
    let codes = s.codes();
    assert!(codes.is_empty(), "{codes:?}");
}

fn main() {
    runner::run(
        "navs",
        &[
            (
                "pagination_shows_the_page_and_moves",
                pagination_shows_the_page_and_moves,
            ),
            (
                "a_bound_page_past_the_total_is_held_to_it",
                a_bound_page_past_the_total_is_held_to_it,
            ),
            (
                "steps_mark_done_current_failed_and_to_come",
                steps_mark_done_current_failed_and_to_come,
            ),
            (
                "a_clickable_step_becomes_current",
                a_clickable_step_becomes_current,
            ),
            (
                "a_long_breadcrumb_folds_and_opens",
                a_long_breadcrumb_folds_and_opens,
            ),
            (
                "a_breadcrumb_item_runs_on_select_with_the_item",
                a_breadcrumb_item_runs_on_select_with_the_item,
            ),
            (
                "a_tree_row_is_selected_and_runs_on_select",
                a_tree_row_is_selected_and_runs_on_select,
            ),
            (
                "a_tree_that_takes_several_adds_and_takes_out",
                a_tree_that_takes_several_adds_and_takes_out,
            ),
            ("facts_show_values_and_dashes", facts_show_values_and_dashes),
            (
                "sources_are_numbered_by_first_citation",
                sources_are_numbered_by_first_citation,
            ),
        ],
    );
}
