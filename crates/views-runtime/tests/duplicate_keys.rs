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

/// A loop over groups, each with a loop over its rows keyed by `k`.
const NESTED: &str = r#"<View local={{ gs: [] }}><For each={local.gs} as="g"><For each={g.xs} as="x" key={x.k}><Text>{x.v}</Text></For></For></View>"#;

/// Build every row of the inner loop in every group.
fn build_nested(rt: &Runtime) {
    let outer = find(rt, "For", 0);
    let inner = find(rt, "For", 1);
    for f in rt.for_frames(outer, &Frame::root()) {
        rt.for_frames(inner, &f);
    }
}

fn groups(rt: &Runtime, groups: &[&[&str]]) {
    let gs = groups
        .iter()
        .map(|keys| {
            let mut m = BTreeMap::new();
            m.insert("xs".to_string(), keyed(keys));
            Value::map(m)
        })
        .collect();
    rt.set(&["local".into(), "gs".into()], Value::list(gs))
        .expect("set");
    build_nested(rt);
}

fn warned(rt: &Runtime) -> usize {
    codes(rt).iter().filter(|c| *c == "duplicate-key").count()
}

/// Given a loop inside a loop whose first group repeats a key, when that group's keys stop
/// repeating, then the warning is gone.
#[test]
fn a_nested_loop_clears_the_warning_once_keys_stop_repeating() {
    let rt = runtime(NESTED);
    groups(&rt, &[&["a", "a"], &["b"]]);
    assert_eq!(warned(&rt), 1);
    groups(&rt, &[&["a", "c"], &["b"]]);
    assert_eq!(warned(&rt), 0);
}

/// Given two groups that both repeat a key, when only one of them is fixed, then the warning
/// stays, and it goes once both are.
#[test]
fn a_nested_loop_warns_while_any_group_repeats() {
    let rt = runtime(NESTED);
    groups(&rt, &[&["a", "a"], &["b", "b"]]);
    assert_eq!(warned(&rt), 1);
    groups(&rt, &[&["a", "c"], &["b", "b"]]);
    assert_eq!(warned(&rt), 1);
    groups(&rt, &[&["a", "c"], &["b", "d"]]);
    assert_eq!(warned(&rt), 0);
}

/// Given a group that repeats a key, when that group leaves the list, then the warning is
/// gone; when the list of groups is no list at all, it is gone too.
#[test]
fn a_nested_loop_forgets_groups_that_left() {
    let rt = runtime(NESTED);
    groups(&rt, &[&["b"], &["a", "a"]]);
    assert_eq!(warned(&rt), 1);
    groups(&rt, &[&["b"]]);
    assert_eq!(warned(&rt), 0);
    groups(&rt, &[&["a", "a"]]);
    assert_eq!(warned(&rt), 1);
    rt.set(&["local".into(), "gs".into()], Value::Null)
        .expect("set");
    build_nested(&rt);
    assert_eq!(warned(&rt), 0);
}

/// Three loops deep: sections, each with groups, each with rows keyed by `k`.
const DEEP: &str = r#"<View local={{ ss: [] }}><For each={local.ss} as="s"><For each={s.gs} as="g"><For each={g.xs} as="x" key={x.k}><Text>{x.v}</Text></For></For></For></View>"#;

/// Set the sections to `ss` (each a list of groups, each a list of keys) and build every row.
fn sections(rt: &Runtime, ss: &[&[&[&str]]]) {
    let map = |key: &str, v: Value| {
        let mut m = BTreeMap::new();
        m.insert(key.to_string(), v);
        Value::map(m)
    };
    let ss = ss
        .iter()
        .map(|gs| {
            let gs = gs.iter().map(|keys| map("xs", keyed(keys))).collect();
            map("gs", Value::list(gs))
        })
        .collect();
    rt.set(&["local".into(), "ss".into()], Value::list(ss))
        .expect("set");
    let (top, mid, inner) = (find(rt, "For", 0), find(rt, "For", 1), find(rt, "For", 2));
    for s in rt.for_frames(top, &Frame::root()) {
        for g in rt.for_frames(mid, &s) {
            rt.for_frames(inner, &g);
        }
    }
}

/// Given three loops deep where one group in the middle loop repeats a key, when that group
/// leaves its section while the sections stay, then the warning is gone; when a group in
/// another section repeats a key, it is back, and it goes when that whole section leaves.
#[test]
fn three_loops_deep_forget_a_middle_row_that_left() {
    let rt = runtime(DEEP);
    sections(&rt, &[&[&["a"], &["b", "b"]], &[&["c"]]]);
    assert_eq!(warned(&rt), 1);
    sections(&rt, &[&[&["a"]], &[&["c"]]]);
    assert_eq!(warned(&rt), 0);
    sections(&rt, &[&[&["a"]], &[&["c"], &["d", "d"]]]);
    assert_eq!(warned(&rt), 1);
    sections(&rt, &[&[&["a"]]]);
    assert_eq!(warned(&rt), 0);
}

/// Given three loops deep where groups in two sections repeat a key, when one is fixed, then
/// the warning stays until the other is fixed too.
#[test]
fn three_loops_deep_warn_while_any_group_repeats() {
    let rt = runtime(DEEP);
    sections(&rt, &[&[&["a", "a"]], &[&["b", "b"]]]);
    assert_eq!(warned(&rt), 1);
    sections(&rt, &[&[&["a", "c"]], &[&["b", "b"]]]);
    assert_eq!(warned(&rt), 1);
    sections(&rt, &[&[&["a", "c"]], &[&["b", "d"]]]);
    assert_eq!(warned(&rt), 0);
}
