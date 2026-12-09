// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Nothing stores a text longer than the text limit: a write through a field's `bind` and an
//! action cut it to the limit, on a character boundary, and say so with `limit-text`.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime, Value};

const SRC: &str = r#"<View local={{ s: "", tags: [] }}>
  <TextField bind={local.s} />
  <Button onClick={set(local.s, event)}>Set</Button>
  <Button onClick={append(local.tags, event)}>Add</Button>
</View>"#;

fn rt() -> Runtime {
    Runtime::new(
        Doc::parse(SRC, &Limits::default()),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn find(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(nth)
        .unwrap()
}

fn stored(rt: &Runtime) -> usize {
    rt.get(&["local".into(), "s".into()]).to_text().len()
}

fn cut_warnings(rt: &Runtime) -> usize {
    rt.diagnostics()
        .iter()
        .filter(|d| d.code == "limit-text")
        .count()
}

const LIMIT: usize = 16 * 1024;

#[test]
fn the_limit_is_sixteen_kilobytes() {
    assert_eq!(Limits::default().max_text, LIMIT);
    assert_eq!(rt().max_text(), LIMIT);
}

#[test]
fn a_write_through_bind_keeps_the_limit_and_cuts_one_past_it() {
    let r = rt();
    let (f, field) = (Frame::root(), find(&r, "TextField", 0));
    r.write_bind(field, &f, Value::str("a".repeat(LIMIT)))
        .unwrap();
    assert_eq!(stored(&r), LIMIT);
    assert_eq!(cut_warnings(&r), 0, "exactly the limit is no cut");
    r.write_bind(field, &f, Value::str("a".repeat(LIMIT + 1)))
        .unwrap();
    assert_eq!(stored(&r), LIMIT);
    assert_eq!(cut_warnings(&r), 1);
    // The next write that fits takes the warning down.
    r.write_bind(field, &f, Value::str("short")).unwrap();
    assert_eq!(stored(&r), 5);
    assert_eq!(cut_warnings(&r), 0);
}

#[test]
fn a_cut_falls_on_a_character_boundary() {
    let r = rt();
    let (f, field) = (Frame::root(), find(&r, "TextField", 0));
    // One byte, then two-byte letters: the limit falls inside the last one.
    let text = format!("a{}", "é".repeat(LIMIT / 2));
    r.write_bind(field, &f, Value::str(&text)).unwrap();
    let s = r.get(&["local".into(), "s".into()]).to_text();
    assert_eq!(s.len(), LIMIT - 1);
    assert!(text.starts_with(&s));
}

#[test]
fn an_action_stores_at_most_the_limit() {
    let r = rt();
    let set = find(&r, "Button", 0);
    r.dispatch(
        set,
        "onClick",
        &Frame::root(),
        Value::str("b".repeat(LIMIT * 4)),
    );
    assert_eq!(stored(&r), LIMIT);
    assert_eq!(cut_warnings(&r), 1);
    // A run that cuts nothing replaces the warning of the last.
    r.dispatch(set, "onClick", &Frame::root(), Value::str("b"));
    assert_eq!(stored(&r), 1);
    assert_eq!(cut_warnings(&r), 0);
}

#[test]
fn a_text_added_to_a_list_is_cut_too() {
    let r = rt();
    let add = find(&r, "Button", 1);
    r.dispatch(
        add,
        "onClick",
        &Frame::root(),
        Value::str("c".repeat(LIMIT + 9)),
    );
    let tags = r.get(&["local".into(), "tags".into()]);
    let items = tags.as_list().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].to_text().len(), LIMIT);
    assert_eq!(cut_warnings(&r), 1);
}
