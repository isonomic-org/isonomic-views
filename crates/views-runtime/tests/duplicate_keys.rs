// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rows of a `For` whose `key` repeats keep their own values and their own component state,
//! and the loop reports `duplicate-key` once.

use std::collections::BTreeMap;
use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};

use views_runtime::{DenyAll, Frame, Host, MemoryStore, Runtime, Value};

fn runtime_with(src: &str, host: Rc<dyn Host>) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn runtime(src: &str) -> Runtime {
    runtime_with(src, Rc::new(DenyAll))
}

fn find(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(nth)
        .expect("node")
}

/// The text of the `nth` `Text` node in every row of the first `For`.
fn rows(rt: &Runtime, nth: usize) -> Vec<String> {
    let each = find(rt, "For", 0);
    let text = find(rt, "Text", nth);
    rt.for_frames(each, &Frame::root())
        .iter()
        .map(|f| rt.text(text, f))
        .collect()
}

fn codes(rt: &Runtime) -> Vec<String> {
    rt.diagnostics().into_iter().map(|d| d.code).collect()
}

const DUP: &str = r#"<View local={{ xs: [{k: "a", v: 1}, {k: "a", v: 2}, {k: "b", v: 3}] }}><For each={local.xs} as="x" key={x.k}><Text>{x.v}</Text></For></View>"#;

/// Given rows keyed `a, a, b` over values 1, 2, 3, when the rows are read,
/// then they show 1, 2 and 3.
#[test]
fn rows_with_the_same_key_keep_their_own_values() {
    let rt = runtime(DUP);
    assert_eq!(rows(&rt, 0), ["1", "2", "3"]);
}

/// Given rows keyed `a, a, b`, when the rows are built, then the three rows
/// have three different instances (separate component state).
#[test]
fn rows_with_the_same_key_have_separate_instances() {
    let rt = runtime(DUP);
    let frames = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    assert_ne!(frames[0].inst, frames[1].inst);
    assert_ne!(frames[0].inst, frames[2].inst);
}

/// Given rows keyed `a, a, b`, when the rows are built twice, then the loop
/// reports `duplicate-key` once.
#[test]
fn a_duplicate_key_is_reported_once() {
    let rt = runtime(DUP);
    let each = find(&rt, "For", 0);
    rt.for_frames(each, &Frame::root());
    rt.for_frames(each, &Frame::root());
    let n = codes(&rt).iter().filter(|c| *c == "duplicate-key").count();
    assert_eq!(n, 1);
}

/// Given keys that repeat in any pattern over six rows, when the rows are
/// built, then every row shows its own value and all instances differ.
#[test]
fn any_pattern_of_repeated_keys_keeps_rows_apart() {
    for pattern in ["aaaaaa", "abab ab", "abcabc", "aabbcc", "abcdef"] {
        let items: Vec<String> = pattern
            .chars()
            .filter(|c| !c.is_whitespace())
            .enumerate()
            .map(|(i, k)| format!(r#"{{k: "{k}", v: {i}}}"#))
            .collect();
        let src = format!(
            r#"<View local={{{{ xs: [{}] }}}}><For each={{local.xs}} as="x" key={{x.k}}><Text>{{x.v}}</Text></For></View>"#,
            items.join(", ")
        );
        let rt = runtime(&src);
        let want: Vec<String> = (0..items.len()).map(|i| i.to_string()).collect();
        assert_eq!(rows(&rt, 0), want, "{pattern}");
        let frames = rt.for_frames(find(&rt, "For", 0), &Frame::root());
        let mut insts: Vec<_> = frames.iter().map(|f| f.inst.clone()).collect();
        insts.sort();
        insts.dedup();
        assert_eq!(insts.len(), items.len(), "{pattern}");
        let warned = codes(&rt).iter().any(|c| c == "duplicate-key");
        assert_eq!(warned, pattern != "abcdef", "{pattern}");
    }
}

/// Rows of the given keys, each `{k, v}` with `v` its position.
fn keyed(keys: &[&str]) -> Value {
    let rows = keys
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let mut m = BTreeMap::new();
            m.insert("k".to_string(), Value::str(k));
            m.insert("v".to_string(), Value::str(i.to_string()));
            Value::map(m)
        })
        .collect();
    Value::list(rows)
}

/// Given rows keyed `a, a, b`, when the list changes so that every key is its
/// own and the rows are built again, then `duplicate-key` is gone.
#[test]
fn the_warning_clears_once_keys_stop_repeating() {
    let rt = runtime(DUP);
    let each = find(&rt, "For", 0);
    rt.for_frames(each, &Frame::root());
    assert!(codes(&rt).iter().any(|c| c == "duplicate-key"));
    rt.set(&["local".into(), "xs".into()], keyed(&["a", "b", "c"]))
        .expect("set");
    rt.for_frames(each, &Frame::root());
    assert!(!codes(&rt).iter().any(|c| c == "duplicate-key"));
    rt.set(&["local".into(), "xs".into()], keyed(&["c", "c"]))
        .expect("set");
    rt.for_frames(each, &Frame::root());
    assert!(codes(&rt).iter().any(|c| c == "duplicate-key"));
}
