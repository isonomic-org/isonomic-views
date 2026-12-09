// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The state actions given values of the wrong kind, too many arguments, or a position that
//! is not there, and what a failure does to the rest of its list.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Effect, FixtureHost, Frame, Host, MemoryStore, Runtime, Value};

const STATE: &str = r#"local={{ n: 3, on: true, note: "hi", rec: {a: 1}, nums: [0, 1, 2, -1], full: range(500), tags: ["x", "y", "z"], out: null }}"#;

fn on(actions: &str, host: Rc<dyn Host>) -> Runtime {
    let src = format!("<View {STATE}><Button onClick={{{actions}}}>x</Button></View>");
    Runtime::new(
        Doc::parse(&src, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn one(actions: &str) -> Runtime {
    on(actions, Rc::new(DenyAll))
}

fn button(rt: &Runtime) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .find(|id| rt.doc().nodes[id].tag == "Button")
        .expect("button")
}

fn click(rt: &Runtime) -> Vec<Effect> {
    rt.dispatch(button(rt), "onClick", &Frame::root(), Value::Null)
}

fn json(rt: &Runtime, path: &str) -> String {
    rt.state(path).to_json().to_string()
}

/// Each case fails with one error that says `want`, stores nothing and leaves one `action`
/// diagnostic.
fn refused(actions: &str, want: &str) {
    let rt = one(actions);
    let before = rt.local();
    let eff = click(&rt);
    assert!(
        matches!(eff.as_slice(), [Effect::Error(m)] if m.contains(want)),
        "{actions}: {eff:?}"
    );
    assert_eq!(rt.local(), before, "{actions}");
    let codes: Vec<String> = rt.diagnostics().into_iter().map(|d| d.code).collect();
    assert_eq!(codes, ["action"], "{actions}");
}

#[test]
fn append_and_remove_need_a_list_or_null() {
    for (actions, want) in [
        ("append(local.n, 1)", "local.n holds a number, not a list"),
        ("append(local.note, 1)", "holds a text, not a list"),
        ("append(local.rec, 1)", "holds a record, not a list"),
        ("append(local.on, 1)", "holds a boolean, not a list"),
        ("remove(local.n, 0)", "holds a number, not a list"),
        ("remove(local.rec, x => true)", "holds a record, not a list"),
    ] {
        refused(actions, want);
    }
    // Null is an empty list to both.
    let rt = one("append(local.out, 1); remove(local.never, 0)");
    let eff = click(&rt);
    assert!(
        eff.iter().all(|e| matches!(e, Effect::Set { .. })),
        "{eff:?}"
    );
    assert_eq!(json(&rt, "local.out"), "[1.0]");
    assert_eq!(json(&rt, "local.never"), "[]");
}

#[test]
fn remove_positions_past_the_end_and_below_zero() {
    refused("remove(local.nums, -1)", "0 or more");
    refused("remove(local.nums, -0.5)", "0 or more");
    // Past the end removes nothing and is no error; a fraction is rounded down.
    for (actions, want) in [
        ("remove(local.nums, 4)", "[0.0,1.0,2.0,-1.0]"),
        ("remove(local.nums, 1000000)", "[0.0,1.0,2.0,-1.0]"),
        ("remove(local.nums, 1.7)", "[0.0,2.0,-1.0]"),
        ("remove(local.nums, -0)", "[1.0,2.0,-1.0]"),
    ] {
        let rt = one(actions);
        let eff = click(&rt);
        assert!(matches!(eff.as_slice(), [Effect::Set { .. }]), "{actions}");
        assert_eq!(json(&rt, "local.nums"), want, "{actions}");
        assert!(rt.diagnostics().is_empty(), "{actions}");
    }
    // A value that is not a number removes the items equal to it.
    let rt = one(r#"remove(local.tags, "y")"#);
    click(&rt);
    assert_eq!(json(&rt, "local.tags"), r#"["x","z"]"#);
}

#[test]
fn toggle_needs_true_false_or_null() {
    for (actions, want) in [
        (
            "toggle(local.n)",
            "local.n holds a number, not true or false",
        ),
        ("toggle(local.note)", "holds a text"),
        ("toggle(local.tags)", "holds a list"),
    ] {
        refused(actions, want);
    }
    let rt = one("toggle(local.on); toggle(local.out); toggle(local.never)");
    click(&rt);
    assert_eq!(
        [
            json(&rt, "local.on"),
            json(&rt, "local.out"),
            json(&rt, "local.never")
        ],
        ["false", "true", "true"]
    );
}

#[test]
fn too_many_arguments_are_refused() {
    for (actions, want) in [
        (
            "set(local.n, 1, 2)",
            "set takes at most 2 arguments; it was given 3",
        ),
        ("toggle(local.on, 1)", "toggle takes at most 1 argument"),
        ("append(local.tags, 1, 2)", "append takes at most 2"),
        ("remove(local.tags, 0, 1)", "remove takes at most 2"),
        ("reset(local.n, 1)", "reset takes at most 1"),
        (r#"notify("a", "info", 1)"#, "notify takes at most 2"),
    ] {
        refused(actions, want);
    }
}

#[test]
fn open_needs_something_to_open() {
    let h = Rc::new(FixtureHost::default());
    for actions in ["open(local.out)", r#"open("  ")"#] {
        let rt = on(actions, h.clone());
        let eff = click(&rt);
        assert!(
            matches!(eff.as_slice(), [Effect::Error(m)] if m.contains("nothing to open")),
            "{actions}: {eff:?}"
        );
    }
    assert!(h.opened.borrow().is_empty());
}

#[test]
fn a_failed_action_leaves_the_earlier_writes_and_the_list_goes_on() {
    let rt = one("set(local.a, 1); append(local.n, 1); toggle(local.note); set(local.b, 2)");
    let eff = click(&rt);
    assert_eq!(eff.len(), 4, "{eff:?}");
    assert!(matches!(eff[1], Effect::Error(_)) && matches!(eff[2], Effect::Error(_)));
    assert_eq!(
        (json(&rt, "local.a"), json(&rt, "local.b")),
        ("1.0".into(), "2.0".into())
    );
    assert_eq!(json(&rt, "local.n"), "3.0");
    // A refused `open` and a refused `notify` let the list go on as well.
    let rt = one(r#"open("doc:x"); notify("hi"); set(local.c, 1)"#);
    let eff = click(&rt);
    assert_eq!(eff.len(), 3, "{eff:?}");
    assert_eq!(json(&rt, "local.c"), "1.0");
}

#[test]
fn a_request_that_fails_before_the_host_hears_it_stops_the_list() {
    let h = Rc::new(FixtureHost::default());
    for actions in [
        r#"query("a"); set(local.a, 1)"#,
        r#"query("a", local.n.x); set(local.a, 1)"#,
        r#"call("save", 1 / 0); set(local.a, 1)"#,
        r#"call("save", null, data.x); set(local.a, 1)"#,
        r#"call("save", 1, local.out, 4); set(local.a, 1)"#,
    ] {
        let rt = on(actions, h.clone());
        let eff = click(&rt);
        assert!(
            matches!(eff.as_slice(), [Effect::Error(_)]),
            "{actions}: {eff:?}"
        );
        assert_eq!(json(&rt, "local.a"), "null", "{actions}");
    }
}

#[test]
fn a_question_with_nothing_to_ask_stops_the_list() {
    let rt = on(
        r#"confirm(local.out); remove(local.tags, 0)"#,
        Rc::new(FixtureHost::default()),
    );
    let eff = click(&rt);
    assert!(matches!(eff.as_slice(), [Effect::Error(_)]), "{eff:?}");
    assert_eq!(json(&rt, "local.tags"), r#"["x","y","z"]"#);
}

#[test]
fn append_past_the_list_limit_is_a_limit_diagnostic() {
    let rt = one("append(local.full, 1)");
    let before = rt.local();
    let eff = click(&rt);
    assert!(
        matches!(eff.as_slice(), [Effect::Error(m)] if m.contains("at most 500 items")),
        "{eff:?}"
    );
    assert_eq!(rt.local(), before);
    let codes: Vec<String> = rt.diagnostics().into_iter().map(|d| d.code).collect();
    assert_eq!(codes, ["limit-state"]);
}
