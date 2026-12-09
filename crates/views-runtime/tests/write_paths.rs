// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which paths an action may write, and what it reports when it cannot.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Effect, Frame, MemoryStore, Runtime, Value};

fn rt(src: &str) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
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

#[test]
fn a_whole_scope_is_not_a_writable_path() {
    for actions in [
        "set(local, 5)",
        "set(shared, 5)",
        "toggle(local)",
        "append(shared, 1)",
        "reset(local)",
    ] {
        let src = format!(
            "<View local={{{{ n: 1, m: 2 }}}} shared={{{{ s: 1 }}}}><Button onClick={{{actions}}}>x</Button></View>"
        );
        let rt = rt(&src);
        let (local, shared) = (rt.local(), rt.shared());
        let eff = rt.dispatch(
            find(&rt, "Button", 0),
            "onClick",
            &Frame::root(),
            Value::Null,
        );
        assert_eq!(rt.local(), local, "{actions}: {eff:?}");
        assert_eq!(rt.shared(), shared, "{actions}: {eff:?}");
        assert!(
            matches!(eff.as_slice(), [Effect::Error(_)]),
            "{actions}: {eff:?}"
        );
        let codes: Vec<String> = rt.diagnostics().into_iter().map(|d| d.code).collect();
        assert_eq!(codes, ["action"], "{actions}");
    }
}

#[test]
fn reset_without_a_path_still_restores_all_local_state() {
    let rt =
        rt("<View local={{ n: 1 }}><Button onClick={set(local.n, 2); reset()}>x</Button></View>");
    rt.dispatch(
        find(&rt, "Button", 0),
        "onClick",
        &Frame::root(),
        Value::Null,
    );
    assert_eq!(rt.local().to_text(), r#"{"n":1.0}"#);
}

#[test]
fn a_write_that_stores_nothing_is_not_reported_as_done() {
    for actions in [
        "set(local.items[9], 1)",
        "set(local.items[9].name, 1)",
        "set(local.items.name, 1)",
        "append(local.items[9], 1)",
        "toggle(local.items[9])",
        "remove(local.items[9], 0)",
    ] {
        let src = format!(
            r#"<View local={{{{ items: [{{name: "a"}}, {{name: "b"}}] }}}}><Button onClick={{{actions}}}>x</Button></View>"#
        );
        let rt = rt(&src);
        let before = rt.local();
        let eff = rt.dispatch(
            find(&rt, "Button", 0),
            "onClick",
            &Frame::root(),
            Value::Null,
        );
        assert_eq!(rt.local(), before, "{actions}");
        assert!(
            matches!(eff.as_slice(), [Effect::Error(_)]),
            "{actions}: {eff:?}"
        );
        assert_eq!(rt.diagnostics().len(), 1, "{actions}");
    }
}

#[test]
fn writes_into_existing_items_and_new_records_still_work() {
    let rt = rt(
        r#"<View local={{ items: [{name: "a"}] }}><Button onClick={set(local.items[0].name, "z"); set(local.form.title, "t")}>x</Button></View>"#,
    );
    let eff = rt.dispatch(
        find(&rt, "Button", 0),
        "onClick",
        &Frame::root(),
        Value::Null,
    );
    assert!(
        eff.iter().all(|e| matches!(e, Effect::Set { .. })),
        "{eff:?}"
    );
    assert_eq!(
        rt.local().to_text(),
        r#"{"form":{"title":"t"},"items":[{"name":"z"}]}"#
    );
}

#[test]
fn a_removed_loop_item_is_not_written() {
    let rt = rt(
        r#"<View shared={{ items: [1, 2] }}><For each={shared.items} as="it"><Button onClick={set(it, 9)}>x</Button></For></View>"#,
    );
    let frames = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    rt.set_state("shared.items", Value::list(vec![Value::Num(1.0)]))
        .unwrap();
    let eff = rt.dispatch(find(&rt, "Button", 0), "onClick", &frames[1], Value::Null);
    assert!(matches!(eff.as_slice(), [Effect::Error(_)]), "{eff:?}");
    assert_eq!(rt.shared().field("items").to_json().to_string(), "[1.0]");
}

#[test]
fn set_state_refuses_a_missing_position() {
    let rt = rt("<View local={{ items: [1] }}></View>");
    assert!(rt.set_state("local.items.3", Value::Num(1.0)).is_err());
    assert!(rt.set_state("local.items.0", Value::Num(5.0)).is_ok());
    assert_eq!(rt.local().to_text(), r#"{"items":[5.0]}"#);
}

#[test]
fn a_syntax_error_in_an_action_list_is_a_diagnostic() {
    let rt = rt(
        "<View local={{ n: 1 }}><Button onClick={set(local.n, 1) set(local.n, 2)}>x</Button></View>",
    );
    let eff = rt.dispatch(
        find(&rt, "Button", 0),
        "onClick",
        &Frame::root(),
        Value::Null,
    );
    assert!(matches!(eff.as_slice(), [Effect::Error(_)]), "{eff:?}");
    let d = rt.diagnostics();
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].code, "expr-syntax");
    assert!(d[0].message.starts_with("onClick: "), "{}", d[0].message);
}

#[test]
fn a_fixed_action_list_drops_its_syntax_error_with_the_new_document() {
    let mut rt = rt(
        "<View local={{ n: 1 }}><Button onClick={set(local.n, 1) set(local.n, 2)}>x</Button></View>",
    );
    let id = find(&rt, "Button", 0);
    rt.dispatch(id, "onClick", &Frame::root(), Value::Null);
    assert_eq!(rt.diagnostics().len(), 1);
    // An unrelated edit keeps it; fixing the list drops it before the list runs again.
    let same = rt.doc().reparse(
        "<View local={{ n: 2 }}><Button onClick={set(local.n, 1) set(local.n, 2)}>x</Button></View>",
        &Limits::default(),
    );
    rt.set_doc(same.0);
    assert_eq!(rt.diagnostics().len(), 1);
    // Another syntax error replaces the message.
    let before = rt.diagnostics()[0].message.clone();
    let other = rt.doc().reparse(
        "<View local={{ n: 2 }}><Button onClick={set(local.n, 1); set(local.n,, 2)}>x</Button></View>",
        &Limits::default(),
    );
    rt.set_doc(other.0);
    let d = rt.diagnostics();
    assert_eq!(d.len(), 1);
    assert_ne!(d[0].message, before);
    let fresh = rt.dispatch(
        find(&rt, "Button", 0),
        "onClick",
        &Frame::root(),
        Value::Null,
    );
    let Effect::Error(msg) = &fresh[0] else {
        panic!("{fresh:?}")
    };
    assert_eq!(d[0].message, format!("onClick: {msg}"));
    let fixed = rt.doc().reparse(
        "<View local={{ n: 2 }}><Button onClick={set(local.n, 1); set(local.n, 2)}>x</Button></View>",
        &Limits::default(),
    );
    rt.set_doc(fixed.0);
    assert_eq!(find(&rt, "Button", 0), id);
    assert!(rt.diagnostics().is_empty(), "{:?}", rt.diagnostics());
}

#[test]
fn a_loop_variable_named_like_a_scope_is_written_where_it_is_read() {
    let rt = rt(
        r#"<View local={{ n: 1 }} shared={{ items: [1, 2, 3] }}><For each={shared.items} as="local"><Button onClick={set(local, local + 10)}>x</Button></For></View>"#,
    );
    let frames = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    let eff = rt.dispatch(find(&rt, "Button", 0), "onClick", &frames[1], Value::Null);
    assert_eq!(rt.local().to_text(), r#"{"n":1.0}"#, "{eff:?}");
    assert_eq!(
        rt.shared().field("items").to_json().to_string(),
        "[1.0,12.0,3.0]"
    );
}

#[test]
fn a_loop_variable_named_shared_over_computed_items_is_not_writable() {
    let rt = rt(
        r#"<View shared={{ s: 1 }}><For each={[1, 2]} as="shared"><Button onClick={set(shared, 5)}>x</Button></For></View>"#,
    );
    let frames = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    let before = rt.shared();
    let eff = rt.dispatch(find(&rt, "Button", 0), "onClick", &frames[0], Value::Null);
    assert!(matches!(eff.as_slice(), [Effect::Error(_)]), "{eff:?}");
    assert_eq!(rt.shared(), before);
}

/// One press of the only button in `src`.
fn press(rt: &Runtime, nth: usize) -> Vec<Effect> {
    rt.dispatch(
        find(rt, "Button", nth),
        "onClick",
        &Frame::root(),
        Value::Null,
    )
}

#[test]
fn a_path_through_null_makes_the_records_it_needs() {
    let rt =
        rt("<View local={{ a: null }}><Button onClick={set(local.a.b.c, 1)}>x</Button></View>");
    let eff = press(&rt, 0);
    assert!(matches!(eff.as_slice(), [Effect::Set { .. }]), "{eff:?}");
    assert_eq!(rt.local().to_text(), r#"{"a":{"b":{"c":1.0}}}"#);
}

#[test]
fn a_path_through_a_number_a_text_or_a_truth_is_refused() {
    for (actions, want) in [
        (
            "set(local.n.x, 1)",
            "local.n holds a number; it has no field 'x'",
        ),
        ("set(local.t.x.y, 1)", "local.t holds a text"),
        ("toggle(local.b.x)", "local.b holds a boolean"),
        ("append(local.rows[0].x, 1)", "local.rows.0 holds a number"),
        ("reset(local.n.x)", "holds a number"),
    ] {
        let src = format!(
            r#"<View local={{{{ n: 3, t: "hi", b: true, rows: [1] }}}}><Button onClick={{{actions}}}>x</Button></View>"#
        );
        let rt = rt(&src);
        let before = rt.local();
        let eff = press(&rt, 0);
        assert!(
            matches!(eff.as_slice(), [Effect::Error(m)] if m.contains(want)),
            "{actions}: {eff:?}"
        );
        assert_eq!(rt.local(), before, "{actions}");
    }
}

#[test]
fn a_position_at_or_past_the_end_or_below_zero_is_refused() {
    for actions in [
        "set(local.items[1], 1)",
        "set(local.items[-1], 1)",
        "set(local.items[0.5], 1)",
    ] {
        let rt = rt(&format!(
            "<View local={{{{ items: [0] }}}}><Button onClick={{{actions}}}>x</Button></View>"
        ));
        let eff = press(&rt, 0);
        assert!(
            matches!(eff.as_slice(), [Effect::Error(_)]),
            "{actions}: {eff:?}"
        );
        assert_eq!(rt.local().to_text(), r#"{"items":[0.0]}"#, "{actions}");
    }
}

#[test]
fn writes_follow_the_stored_value_when_an_edit_changes_or_drops_a_starting_value() {
    let src = |init: &str| {
        format!(
            "<View local={{{{ {init} }}}}><Button onClick={{set(local.form.title, \"t\"); set(local.gone, 2)}}>x</Button><Button onClick={{reset(local.form); reset(local.gone)}}>y</Button></View>"
        )
    };
    let mut rt = rt(&src("form: {title: \"\"}, gone: 1"));
    press(&rt, 0);
    // The edit makes `form` a number and drops `gone`; the stored values stay.
    let (next, _) = rt.doc().reparse(&src("form: 5"), &Limits::default());
    rt.set_doc(next);
    assert_eq!(rt.local().to_text(), r#"{"form":{"title":"t"},"gone":2.0}"#);
    let eff = press(&rt, 0);
    assert!(
        eff.iter().all(|e| matches!(e, Effect::Set { .. })),
        "{eff:?}"
    );
    // A reset takes the new starting values: the number, and null for a dropped field.
    press(&rt, 1);
    assert_eq!(rt.local().to_text(), r#"{"form":5.0,"gone":null}"#);
    // Now the stored value is a number, and a path through it is refused.
    let eff = press(&rt, 0);
    assert!(matches!(eff[0], Effect::Error(_)), "{eff:?}");
    assert_eq!(rt.state("local.form"), Value::Num(5.0));
}
