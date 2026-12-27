// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `increment`, `insertAt` and `if` in action lists.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Effect, FixtureHost, Frame, Host, MemoryStore, Runtime, Value};

const STATE: &str =
    r#"local={{ n: 3, word: "hi", none: null, items: ["a", "b"], log: [], flag: false }}"#;

fn rt_with(actions: &str, host: Rc<dyn Host>) -> Runtime {
    let src = format!("<View {STATE}><Button onClick={{{actions}}}>x</Button></View>");
    Runtime::new(
        Doc::parse(&src, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn button(rt: &Runtime) -> NodeId {
    (rt.doc().preorder().into_iter())
        .find(|id| rt.doc().nodes[id].tag == "Button")
        .unwrap()
}

fn press(actions: &str) -> (Runtime, Vec<Effect>) {
    let rt = rt_with(actions, Rc::new(DenyAll));
    let eff = rt.dispatch(button(&rt), "onClick", &Frame::root(), Value::Null);
    (rt, eff)
}

fn json(rt: &Runtime, name: &str) -> String {
    rt.get(&["local".to_string(), name.to_string()])
        .to_json()
        .to_string()
        .replace(".0,", ",")
        .replace(".0]", "]")
        .trim_end_matches(".0")
        .to_string()
}

fn errors(eff: &[Effect]) -> Vec<String> {
    (eff.iter())
        .filter_map(|e| match e {
            Effect::Error(m) => Some(m.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn increment_adds_one_or_by_and_counts_null_as_zero() {
    let (rt, eff) = press("increment(local.n); increment(local.n, -5); increment(local.none, 2.5)");
    assert!(errors(&eff).is_empty(), "{eff:?}");
    assert_eq!(json(&rt, "n"), "-1");
    assert_eq!(json(&rt, "none"), "2.5");
}

#[test]
fn increment_refuses_what_is_not_a_number() {
    let (rt, eff) = press(r#"increment(local.word); increment(local.n, "2"); increment(local.n)"#);
    let errs = errors(&eff);
    assert_eq!(errs.len(), 2, "{errs:?}");
    assert!(errs[0].contains("not a number"), "{}", errs[0]);
    assert!(errs[1].contains("by is a text"), "{}", errs[1]);
    // A failed action leaves the list going on.
    assert_eq!(json(&rt, "n"), "4");
    assert_eq!(json(&rt, "word"), "\"hi\"");
}

#[test]
fn insert_at_puts_the_item_before_the_position_and_past_the_end_adds_it_last() {
    let (rt, eff) = press(
        r#"insertAt(local.items, 0, "z"); insertAt(local.items, 1.7, "y"); insertAt(local.items, 99, "end"); insertAt(local.none, 0, 1)"#,
    );
    assert!(errors(&eff).is_empty(), "{eff:?}");
    assert_eq!(json(&rt, "items"), r#"["z","y","a","b","end"]"#);
    assert_eq!(json(&rt, "none"), "[1]");
}

#[test]
fn insert_at_refuses_a_negative_position_a_text_position_and_a_value_that_is_no_list() {
    let (rt, eff) = press(
        r#"insertAt(local.items, -1, "x"); insertAt(local.items, "0", "x"); insertAt(local.n, 0, 1)"#,
    );
    assert_eq!(errors(&eff).len(), 3, "{eff:?}");
    assert_eq!(json(&rt, "items"), r#"["a","b"]"#);
}

#[test]
fn if_runs_one_branch_in_place_and_the_rest_after_it() {
    let (rt, eff) = press(
        r#"append(local.log, 1); if(local.n > 2, [append(local.log, "then"), append(local.log, 2)], append(local.log, "else")); append(local.log, 3)"#,
    );
    assert!(errors(&eff).is_empty(), "{eff:?}");
    assert_eq!(json(&rt, "log"), r#"[1,"then",2,3]"#);
    let (rt, _) = press(r#"if(local.flag, append(local.log, "then"), append(local.log, "else"))"#);
    assert_eq!(json(&rt, "log"), r#"["else"]"#);
}

#[test]
fn a_missing_else_runs_nothing_and_an_empty_branch_is_fine() {
    let (rt, eff) = press(r#"if(local.flag, set(local.n, 0)); if(true, []); increment(local.n)"#);
    assert!(errors(&eff).is_empty(), "{eff:?}");
    assert_eq!(json(&rt, "n"), "4");
}

#[test]
fn the_condition_sees_what_the_actions_before_it_stored() {
    let (rt, _) = press(
        r#"set(local.flag, true); if(local.flag, set(local.word, "seen"), set(local.word, "stale"))"#,
    );
    assert_eq!(json(&rt, "word"), r#""seen""#);
}

#[test]
fn ifs_nest() {
    let (rt, _) = press(
        r#"if(local.n > 1, if(local.n > 5, set(local.word, "big"), set(local.word, "mid")), set(local.word, "small"))"#,
    );
    assert_eq!(json(&rt, "word"), r#""mid""#);
}

#[test]
fn a_condition_that_fails_runs_neither_branch_and_says_so() {
    let (rt, eff) =
        press(r#"if(nosuch.x > 1, set(local.n, 1), set(local.n, 2)); increment(local.n)"#);
    let errs = errors(&eff);
    assert_eq!(errs.len(), 1, "{errs:?}");
    assert!(errs[0].starts_with("if:"), "{}", errs[0]);
    assert_eq!(json(&rt, "n"), "4");
    assert!(rt.diagnostics().iter().any(|d| d.code == "action"));
}

#[test]
fn a_question_inside_a_branch_holds_the_rest_of_the_whole_list() {
    let rt = rt_with(
        r#"if(true, [confirm("Sure?"), append(local.log, "in")]); append(local.log, "after")"#,
        Rc::new(FixtureHost::default()),
    );
    let eff = rt.dispatch(button(&rt), "onClick", &Frame::root(), Value::Null);
    assert!(matches!(eff.last(), Some(Effect::Confirm(_))), "{eff:?}");
    assert_eq!(json(&rt, "log"), "[]");
    rt.answer(true);
    assert_eq!(json(&rt, "log"), r#"["in","after"]"#);
}
