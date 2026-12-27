// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Moving an item of a `For reorder` list: the new order is written through `each`, the item
//! is found by its value, so a list that changed meanwhile moves the right item or none, and
//! a list that names no state cannot be reordered.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime, Value};

fn runtime(src: &str) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn for_node(rt: &Runtime) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .find(|id| rt.doc().nodes[id].tag == "For")
        .unwrap()
}

fn texts(v: Value) -> Vec<String> {
    match v {
        Value::List(l) => l.iter().map(Value::to_text).collect(),
        v => panic!("not a list: {v:?}"),
    }
}

const SRC: &str = r#"<View version="0.1" local={{ items: ["a", "b", "c", "d"] }}><For each={local.items} reorder><Text>{item}</Text></For></View>"#;

#[test]
fn an_item_moves_to_its_new_place_in_state() {
    let rt = runtime(SRC);
    let id = for_node(&rt);
    let root = Frame::root();
    let moved = rt.reorder(id, &root, &Value::str("a"), 0, 2).unwrap();
    assert_eq!(moved, Some((0, 2)));
    assert_eq!(texts(rt.state("local.items")), ["b", "c", "a", "d"]);
    let moved = rt.reorder(id, &root, &Value::str("d"), 3, 0).unwrap();
    assert_eq!(moved, Some((3, 0)));
    assert_eq!(texts(rt.state("local.items")), ["d", "b", "c", "a"]);
}

#[test]
fn a_drop_on_itself_or_of_a_gone_item_moves_nothing() {
    let rt = runtime(SRC);
    let id = for_node(&rt);
    let root = Frame::root();
    assert_eq!(rt.reorder(id, &root, &Value::str("b"), 1, 1).unwrap(), None);
    assert_eq!(rt.reorder(id, &root, &Value::str("z"), 0, 0).unwrap(), None);
    // A place past the end is the last place.
    assert_eq!(
        rt.reorder(id, &root, &Value::str("a"), 0, 99).unwrap(),
        Some((0, 3))
    );
    assert_eq!(texts(rt.state("local.items")), ["b", "c", "d", "a"]);
}

#[test]
fn a_list_that_names_no_state_cannot_be_reordered() {
    let rt = runtime(
        r#"<View version="0.1"><For each={["a", "b"]} reorder><Text>{item}</Text></For></View>"#,
    );
    let id = for_node(&rt);
    let err = rt
        .reorder(id, &Frame::root(), &Value::str("a"), 0, 1)
        .unwrap_err();
    assert!(err.contains("each"), "{err}");
    rt.reorder_failed(id, &err);
    assert!(
        rt.diagnostics().iter().any(|d| d.code == "bad-bind"),
        "the reader's move that could not be written is reported"
    );
}

#[test]
fn of_equal_items_the_one_dragged_moves() {
    let rt = runtime(
        r#"<View version="0.1" local={{ items: ["a", "b", "a"] }}><For each={local.items} reorder><Text>{item}</Text></For></View>"#,
    );
    let id = for_node(&rt);
    let root = Frame::root();
    // The second "a", at place 2, moves to the front; the first stays where it was.
    let moved = rt.reorder(id, &root, &Value::str("a"), 2, 0).unwrap();
    assert_eq!(moved, Some((2, 0)));
    assert_eq!(texts(rt.state("local.items")), ["a", "a", "b"]);
    // A stale place falls back to finding the item by value.
    let moved = rt.reorder(id, &root, &Value::str("b"), 0, 0).unwrap();
    assert_eq!(moved, Some((2, 0)));
    assert_eq!(texts(rt.state("local.items")), ["b", "a", "a"]);
}
