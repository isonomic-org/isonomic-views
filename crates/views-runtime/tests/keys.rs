// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Key names, the `keys` an `onKey` listens to, and `onHover`, which nobody pressed.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{
    Effect, FixtureHost, Frame, MemoryStore, Runtime, Value, is_typing, key_name, parse_key,
};

fn rt(src: &str) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(FixtureHost::default().with_result("save", Value::str("saved"))),
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn node(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    let doc = rt.doc();
    doc.preorder()
        .into_iter()
        .filter(|id| doc.nodes[id].tag == tag)
        .nth(nth)
        .expect("node")
}

fn local(rt: &Runtime, field: &str) -> Value {
    rt.get(&["local".into(), field.into()])
}

#[test]
fn a_key_is_named_with_its_modifiers_in_order() {
    let k = |t: &str| parse_key(t);
    assert_eq!(k("ctrl+k").as_deref(), Some("ctrl+k"));
    assert_eq!(k("K").as_deref(), Some("k"));
    assert_eq!(k("Shift+Ctrl+K").as_deref(), Some("ctrl+shift+k"));
    assert_eq!(k("cmd+Enter").as_deref(), Some("meta+enter"));
    assert_eq!(k("Control+Option+Del").as_deref(), Some("ctrl+alt+delete"));
    assert_eq!(k(" Esc ").as_deref(), Some("escape"));
    assert_eq!(k("ArrowUp").as_deref(), Some("up"));
    assert_eq!(k("return").as_deref(), Some("enter"));
    assert_eq!(k("F12").as_deref(), Some("f12"));
    assert_eq!(k("?").as_deref(), Some("?"));
    assert_eq!(k("+").as_deref(), Some("+"));
    assert_eq!(k("ctrl++").as_deref(), Some("ctrl++"));
    assert_eq!(k("é").as_deref(), Some("é"));
    // Nothing a key is.
    for bad in [
        "", "ctrl", "ctrl+", "hyper+k", "f13", "enterr", "ab", "ctrl+ab", "\t",
    ] {
        assert_eq!(k(bad), None, "{bad:?}");
    }
    // What the reader pressed, as the platform names it.
    assert_eq!(
        key_name("a", true, false, true, false).as_deref(),
        Some("ctrl+shift+a")
    );
    assert_eq!(
        key_name("escape", false, false, false, false).as_deref(),
        Some("escape")
    );
    assert_eq!(
        key_name("up", false, true, false, true).as_deref(),
        Some("alt+meta+up")
    );
    assert_eq!(key_name("shift", false, false, true, false), None);
    assert!(is_typing("a") && is_typing("shift+a") && is_typing("space"));
    assert!(!is_typing("ctrl+a") && !is_typing("escape") && !is_typing("shift+enter"));
}

const KEYS: &str = r#"<View local={{ got: [], n: 0 }} onKey={append(local.got, event)} keys={["ctrl+k", "Escape", "?", "ctrl+s"]}>
<Text>x</Text></View>"#;

#[test]
fn only_the_listed_keys_run_on_key() {
    let rt = rt(KEYS);
    let root = node(&rt, "View", 0);
    let f = Frame::root();
    for name in ["ctrl+k", "escape", "?", "a", "ctrl+j", "enter"] {
        rt.key(root, &f, name, false);
    }
    // A listed key that types does not run while a field has the focus; a chord does.
    rt.key(root, &f, "?", true);
    rt.key(root, &f, "ctrl+s", true);
    assert_eq!(
        local(&rt, "got"),
        Value::list(vec![
            Value::str("ctrl+k"),
            Value::str("escape"),
            Value::str("?"),
            Value::str("ctrl+s"),
        ])
    );
}

#[test]
fn without_keys_every_key_but_typing_runs_on_key() {
    let rt =
        rt(r#"<View local={{ got: [] }} onKey={append(local.got, event)}><Text>x</Text></View>"#);
    let root = node(&rt, "View", 0);
    let f = Frame::root();
    for name in [
        "a",
        "shift+a",
        "space",
        "escape",
        "ctrl+a",
        "f5",
        "shift+enter",
    ] {
        rt.key(root, &f, name, false);
    }
    rt.key(root, &f, "escape", true);
    assert_eq!(
        local(&rt, "got"),
        Value::list(vec![
            Value::str("escape"),
            Value::str("ctrl+a"),
            Value::str("f5"),
            Value::str("shift+enter"),
            Value::str("escape"),
        ])
    );
    // One key as text, and keys from state.
    let one = rt_one(r#"keys="ctrl+k""#);
    assert!(one.0.wants_key(one.1, &f, "ctrl+k", false));
    assert!(!one.0.wants_key(one.1, &f, "escape", false));
    let none = rt_one(r#"keys={[]}"#);
    assert!(!none.0.wants_key(none.1, &f, "escape", false));
    // No onKey: no key is wanted.
    let rt = rt_plain();
    let root = node(&rt, "View", 0);
    assert!(!rt.wants_key(root, &f, "escape", false));
    assert!(rt.key(root, &f, "escape", false).is_empty());
}

fn rt_one(keys: &str) -> (Runtime, NodeId) {
    let rt = rt(&format!(
        r#"<View local={{{{ got: [] }}}} onKey={{append(local.got, event)}} {keys}><Text>x</Text></View>"#
    ));
    let root = node(&rt, "View", 0);
    (rt, root)
}

fn rt_plain() -> Runtime {
    rt(r#"<View local={{ got: [] }}><Text>x</Text></View>"#)
}

#[test]
fn keys_may_come_from_state() {
    let rt = rt(
        r#"<View local={{ got: [], keys: ["j", "k"] }} onKey={append(local.got, event)} keys={local.keys}><Text>x</Text></View>"#,
    );
    let root = node(&rt, "View", 0);
    let f = Frame::root();
    rt.key(root, &f, "j", false);
    rt.set(
        &["local".into(), "keys".into()],
        Value::list(vec![Value::str("x")]),
    )
    .expect("set");
    rt.key(root, &f, "j", false);
    rt.key(root, &f, "x", false);
    assert_eq!(
        local(&rt, "got"),
        Value::list(vec![Value::str("j"), Value::str("x")])
    );
}

#[test]
fn a_key_is_a_press_and_may_call_the_host() {
    let rt = rt(
        r#"<View local={{ r: null }} onKey={call("save", {}, local.r)} keys={["ctrl+s"]}><Text>x</Text></View>"#,
    );
    let root = node(&rt, "View", 0);
    let out = rt.key(root, &Frame::root(), "ctrl+s", false);
    assert!(
        out.iter()
            .all(|e| !matches!(e, Effect::Host { ok: false, .. })),
        "{out:?}"
    );
    assert_eq!(local(&rt, "r"), Value::str("saved"));
}

const HOVER: &str = r#"<View local={{ over: false, n: 0, r: null }}>
<Card onHover={set(local.over, event); set(local.n, local.n + 1)}><Text>a</Text></Card>
<Row onHover={call("save", {}, local.r)}><Text>b</Text></Row>
<Col onHover={confirm("Save?"); call("save", {}, local.r)}><Text>c</Text></Col>
</View>"#;

#[test]
fn hover_runs_with_whether_the_pointer_is_inside() {
    let rt = rt(HOVER);
    let card = node(&rt, "Card", 0);
    let f = Frame::root();
    rt.hover(card, &f, true);
    assert_eq!(
        (local(&rt, "over"), local(&rt, "n")),
        (Value::Bool(true), Value::Num(1.0))
    );
    rt.hover(card, &f, false);
    assert_eq!(
        (local(&rt, "over"), local(&rt, "n")),
        (Value::Bool(false), Value::Num(2.0))
    );
}

#[test]
fn hover_is_no_press_so_a_call_waits_for_a_confirm() {
    let rt = rt(HOVER);
    let f = Frame::root();
    let out = rt.hover(node(&rt, "Row", 0), &f, true);
    assert!(
        matches!(&out[..], [Effect::Host { ok: false, message: Some(m), .. }] if m.contains("confirm")),
        "{out:?}"
    );
    assert_eq!(local(&rt, "r"), Value::Null);
    // After a confirm the reader agreed to, the call is theirs.
    let out = rt.hover(node(&rt, "Col", 0), &f, true);
    assert!(matches!(&out[..], [Effect::Confirm(_)]), "{out:?}");
    rt.answer(true);
    assert_eq!(local(&rt, "r"), Value::str("saved"));
    // The same call behind a press runs.
    let out = rt.dispatch(node(&rt, "Row", 0), "onHover", &f, Value::Bool(true));
    assert!(
        out.iter()
            .all(|e| !matches!(e, Effect::Host { ok: false, .. })),
        "{out:?}"
    );
}
