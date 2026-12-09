// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Action lists on nested lists, loop items, bad paths and bad values.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Effect, Frame, MemoryStore, Runtime, SharedHandle, Value};

const STATE: &str = r#"local={{ n: 3, note: "hi", items: [{name: "a"}, {name: "b"}], nums: [0, 1, 2, "a"], grid: [[1, 2], [3]], full: range(500) }} shared={{ s: 1 }}"#;

fn rt_on(src: &str, store: SharedHandle) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        store,
        Limits::default(),
    )
}

/// A view with the state above and one button that runs `actions`.
fn one(actions: &str) -> Runtime {
    let src = format!("<View {STATE}><Button onClick={{{actions}}}>x</Button></View>");
    rt_on(&src, MemoryStore::handle())
}

fn find(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(nth)
        .unwrap()
}

fn click(rt: &Runtime, nth: usize, frame: &Frame, event: Value) -> Vec<Effect> {
    rt.dispatch(find(rt, "Button", nth), "onClick", frame, event)
}

fn json(rt: &Runtime, path: &str) -> String {
    let p: Vec<String> = path.split('.').map(String::from).collect();
    rt.get(&p).to_json().to_string()
}

fn messages(rt: &Runtime) -> Vec<String> {
    rt.diagnostics()
        .into_iter()
        .filter(|d| d.code == "action")
        .map(|d| d.message)
        .collect()
}

#[test]
fn index_paths_reach_into_nested_lists() {
    let rt = one(
        r#"set(local.grid[0][1], 7); append(local.grid[1], 4); remove(local.grid[0], 0); set(local.items[1].name, "z"); set(local["n"], 4); append(local.grid, local.grid[1])"#,
    );
    let eff = click(&rt, 0, &Frame::root(), Value::Null);
    assert_eq!(eff.len(), 6);
    assert!(
        eff.iter().all(|e| matches!(e, Effect::Set { .. })),
        "{eff:?}"
    );
    assert_eq!(
        eff[0],
        Effect::Set {
            path: "local.grid.0.1".into(),
            value: Value::Num(7.0)
        }
    );
    assert_eq!(json(&rt, "local.grid"), "[[7.0],[3.0,4.0],[3.0,4.0]]");
    assert_eq!(json(&rt, "local.items.1.name"), "\"z\"");
    assert_eq!(json(&rt, "local.n"), "4.0");
    assert!(rt.diagnostics().is_empty());
}

#[test]
fn a_path_that_is_not_writable_state_is_an_error_and_changes_nothing() {
    let cases = [
        ("set(request.x, 1)", "local.* or shared.*"),
        ("set(nope.x, 1)", "local.* or shared.*"),
        ("set(event.x, 1)", "local.* or shared.*"),
        ("toggle(data.flag)", "read-only"),
        ("append(data.rows, 1)", "read-only"),
        ("set(1, 2)", "state path"),
        ("set(local.items[-1], 9)", "state path"),
        ("set(local.items[local.n], 9)", "state path"),
        ("reset(1)", "state path"),
        ("remove(len(local.items), 0)", "state path"),
        ("set()", "needs a path"),
        ("toggle()", "needs a path"),
        ("set(local.n)", "argument 2"),
        ("append(local.items)", "argument 2"),
        ("remove(local.items)", "index or a condition"),
        ("bogus(1)", "unknown action 'bogus'"),
        ("local.n", "must be a call"),
        ("1 + 1", "must be a call"),
    ];
    for (actions, expect) in cases {
        let rt = one(actions);
        let (local, shared) = (rt.local(), rt.shared());
        let eff = click(&rt, 0, &Frame::root(), Value::Num(2.0));
        assert!(
            matches!(eff.as_slice(), [Effect::Error(m)] if m.contains(expect)),
            "{actions}: {eff:?}"
        );
        assert_eq!(rt.local(), local, "{actions}");
        assert_eq!(rt.shared(), shared, "{actions}");
        let msgs = messages(&rt);
        assert!(
            msgs.len() == 1 && msgs[0].contains(expect),
            "{actions}: {msgs:?}"
        );
    }
}

#[test]
fn a_value_that_cannot_be_computed_is_an_error_and_changes_nothing() {
    let cases = [
        ("set(local.n, 1 / 0)", "division"),
        ("set(local.n, x => x)", "function"),
        ("set(local.n, range(501))", "list limit"),
        ("append(local.full, 1)", "at most 500"),
        ("append(local.items, 1 / 0)", "division"),
        ("remove(local.nums, 0 / 0)", "division"),
        ("remove(local.nums, x => x / 0)", "division"),
        ("remove(local.items, x => x.nope.deeper > 1)", "compare"),
    ];
    for (actions, expect) in cases {
        let rt = one(actions);
        let local = rt.local();
        let eff = click(&rt, 0, &Frame::root(), Value::Null);
        assert!(
            matches!(eff.as_slice(), [Effect::Error(m)] if m.contains(expect)),
            "{actions}: {eff:?}"
        );
        assert_eq!(rt.local(), local, "{actions}");
        assert_eq!(rt.diagnostics().len(), 1, "{actions}");
    }
}

#[test]
fn a_list_goes_on_after_an_action_that_failed() {
    let rt = one("set(local.n, 1); bogus(); set(data.x, 1); set(local.note, local.n + 1)");
    let eff = click(&rt, 0, &Frame::root(), Value::Null);
    assert_eq!(eff.len(), 4);
    assert!(matches!(eff[1], Effect::Error(_)) && matches!(eff[2], Effect::Error(_)));
    assert_eq!(json(&rt, "local.n"), "1.0");
    assert_eq!(
        json(&rt, "local.note"),
        "2.0",
        "later actions see earlier ones"
    );
    let msgs = messages(&rt);
    assert_eq!(msgs.len(), 1, "one diagnostic for one prop: {msgs:?}");
    assert!(msgs[0].contains("read-only"), "the latest error: {msgs:?}");
}

#[test]
fn remove_by_position_and_by_condition() {
    let nums = |actions: &str, event: Value| {
        let rt = one(actions);
        let eff = click(&rt, 0, &Frame::root(), event);
        assert!(matches!(eff.as_slice(), [Effect::Set { .. }]), "{eff:?}");
        assert!(rt.diagnostics().is_empty());
        json(&rt, "local.nums")
    };
    assert_eq!(
        nums("remove(local.nums, 2)", Value::Null),
        r#"[0.0,1.0,"a"]"#
    );
    assert_eq!(
        nums("remove(local.nums, 0)", Value::Null),
        r#"[1.0,2.0,"a"]"#
    );
    assert_eq!(nums("remove(local.nums, 3)", Value::Null), "[0.0,1.0,2.0]");
    assert_eq!(
        nums("remove(local.nums, 4)", Value::Null),
        r#"[0.0,1.0,2.0,"a"]"#,
        "past the end removes nothing"
    );
    assert_eq!(
        nums("remove(local.nums, event)", Value::Num(1.0)),
        r#"[0.0,2.0,"a"]"#
    );
    assert_eq!(
        nums("remove(local.nums, x => x == event)", Value::str("a")),
        "[0.0,1.0,2.0]"
    );
    assert_eq!(nums("remove(local.nums, x => true)", Value::Null), "[]");
    assert_eq!(
        nums("remove(local.nums, x => false)", Value::Null),
        r#"[0.0,1.0,2.0,"a"]"#
    );
    assert_eq!(
        nums(
            "remove(local.nums, x => x == local.n - 1 || x == 0)",
            Value::Null
        ),
        r#"[1.0,"a"]"#
    );
}

#[test]
fn append_starts_a_list_and_stops_at_the_limit() {
    let rt = one("append(local.fresh, 1); append(local.fresh, [2]); append(local.fresh, null)");
    click(&rt, 0, &Frame::root(), Value::Null);
    assert_eq!(json(&rt, "local.fresh"), "[1.0,[2.0],null]");

    let rt = one("remove(local.full, 0); append(local.full, 7); append(local.full, 8)");
    let eff = click(&rt, 0, &Frame::root(), Value::Null);
    assert!(matches!(eff[1], Effect::Set { .. }) && matches!(eff[2], Effect::Error(_)));
    assert_eq!(json(&rt, "local.full.499"), "7.0");
    assert_eq!(json(&rt, "local.full.0"), "1.0");
}

#[test]
fn event_values_of_every_shape_reach_the_actions() {
    let rt = one(
        "set(local.a, event); set(local.b, event.user.name); set(local.c, event.missing.deeper); append(local.items, event.user)",
    );
    let event = Value::from_json(&serde_json::json!({"user": {"name": "Ada"}, "n": [1, 2]}));
    click(&rt, 0, &Frame::root(), event.clone());
    assert_eq!(rt.local().field("a"), event);
    assert_eq!(json(&rt, "local.b"), "\"Ada\"");
    assert!(rt.local().field("c").is_null());
    assert_eq!(json(&rt, "local.items.2.name"), "\"Ada\"");
    // A second run with no event overwrites what the first one stored.
    click(&rt, 0, &Frame::root(), Value::Null);
    assert!(rt.local().field("a").is_null() && rt.local().field("b").is_null());
    assert!(rt.diagnostics().is_empty());
}

#[test]
fn nothing_to_run_gives_no_effects() {
    for actions in ["", ";;", " ; "] {
        let rt = one(actions);
        if let Some(b) = rt
            .doc()
            .preorder()
            .into_iter()
            .find(|id| rt.doc().nodes[id].tag == "Button")
        {
            assert!(
                rt.dispatch(b, "onClick", &Frame::root(), Value::Null)
                    .is_empty()
            );
        }
        assert!(messages(&rt).is_empty());
    }
    let rt = one("set(local.n, 1);");
    let f = Frame::root();
    assert_eq!(click(&rt, 0, &f, Value::Null).len(), 1, "a trailing ;");
    let button = find(&rt, "Button", 0);
    assert!(rt.dispatch(button, "onHover", &f, Value::Null).is_empty());
    assert!(
        rt.dispatch(NodeId::MAX, "onClick", &f, Value::Null)
            .is_empty()
    );
    let root = find(&rt, "View", 0);
    assert!(rt.dispatch(root, "local", &f, Value::Null).is_empty());
}

#[test]
fn a_long_list_runs_in_order() {
    let actions = vec!["set(local.n, local.n + 1); append(local.seen, local.n)"; 100].join("; ");
    let rt = one(&actions);
    let eff = click(&rt, 0, &Frame::root(), Value::Null);
    assert_eq!(eff.len(), 200);
    assert_eq!(json(&rt, "local.n"), "103.0");
    assert_eq!(json(&rt, "local.seen.0"), "4.0");
    assert_eq!(json(&rt, "local.seen.99"), "103.0");
}

const ROWS: &str = r#"<View local={{ rows: [{n: 1, tags: ["x", "y"]}, {n: 2, tags: []}] }} shared={{ score: 5 }}>
<For each={local.rows} as="row">
  <Button onClick={set(row.n, row.n + 10); append(row.tags, event); set(local.last, index)}>a</Button>
  <For each={row.tags} as="t" index="j"><Button onClick={set(t, upper(t)); remove(row.tags, j)}>b</Button></For>
  <Button onClick={remove(local.rows, r => r.n == row.n)}>c</Button>
  <Button onClick={set(row.n, 0); reset(row.n); set(row.tags, []); reset(row)}>d</Button>
</For>
<For each={filter(local.rows, r => r.n > 0)} as="row"><Button onClick={set(row.n, 0)}>e</Button></For>
<Button onClick={set(local.rows, []); set(local.extra, 1); set(shared.score, 9); reset()}>f</Button>
<Button onClick={reset(shared.score); reset(shared.never); reset(local.never)}>g</Button>
<Text>{len(local.rows)} rows, {sum(map(local.rows, r => r.n))}</Text>
</View>"#;

#[test]
fn loop_items_are_written_where_they_are_stored() {
    let rt = rt_on(ROWS, MemoryStore::handle());
    let root = Frame::root();
    let outer = find(&rt, "For", 0);
    let text = find(&rt, "Text", 0);
    assert_eq!(rt.text(text, &root), "2 rows, 3");

    let rows = rt.for_frames(outer, &root);
    let eff = click(&rt, 0, &rows[1], Value::str("new"));
    assert_eq!(
        eff[0],
        Effect::Set {
            path: "local.rows.1.n".into(),
            value: Value::Num(12.0)
        }
    );
    assert_eq!(json(&rt, "local.rows.1.tags"), r#"["new"]"#);
    assert_eq!(json(&rt, "local.last"), "1.0");
    assert_eq!(
        json(&rt, "local.rows.0.n"),
        "1.0",
        "the other row is untouched"
    );
    assert_eq!(
        rt.text(text, &root),
        "2 rows, 13",
        "bindings follow the write"
    );

    // An inner loop writes through both loop variables.
    let rows = rt.for_frames(outer, &root);
    let tags = rt.for_frames(find(&rt, "For", 1), &rows[0]);
    assert_eq!(tags.len(), 2);
    let eff = click(&rt, 1, &tags[0], Value::Null);
    assert_eq!(
        eff[0],
        Effect::Set {
            path: "local.rows.0.tags.0".into(),
            value: Value::str("X")
        }
    );
    assert_eq!(json(&rt, "local.rows.0.tags"), r#"["y"]"#);

    // A condition may read the loop variable of the item that was clicked.
    let rows = rt.for_frames(outer, &root);
    click(&rt, 2, &rows[0], Value::Null);
    assert_eq!(json(&rt, "local.rows"), r#"[{"n":12.0,"tags":["new"]}]"#);
    assert_eq!(rt.text(text, &root), "1 rows, 12");
    assert!(rt.diagnostics().is_empty());
}

#[test]
fn items_of_a_computed_list_are_not_writable() {
    let rt = rt_on(ROWS, MemoryStore::handle());
    let frames = rt.for_frames(find(&rt, "For", 2), &Frame::root());
    assert_eq!(frames.len(), 2);
    let before = rt.local();
    let eff = click(&rt, 4, &frames[0], Value::Null);
    assert!(
        matches!(eff.as_slice(), [Effect::Error(m)] if m.contains("local.* or shared.*")),
        "{eff:?}"
    );
    assert_eq!(rt.local(), before);
    assert_eq!(messages(&rt).len(), 1);
}

#[test]
fn reset_restores_starting_values_at_every_depth() {
    let store = MemoryStore::handle();
    let rt = rt_on(ROWS, store.clone());
    let other = rt_on(ROWS, store);
    let root = Frame::root();
    let start = rt.local();

    // One field of one loop item, then the whole item.
    let rows = rt.for_frames(find(&rt, "For", 0), &root);
    let eff = click(&rt, 3, &rows[0], Value::Null);
    assert_eq!(
        eff[1],
        Effect::Set {
            path: "local.rows.0.n".into(),
            value: Value::Num(1.0)
        }
    );
    assert_eq!(rt.local(), start);

    // Everything local, and only local.
    let eff = click(&rt, 4 + 1, &root, Value::Null);
    assert_eq!(
        eff[3],
        Effect::Set {
            path: "local".into(),
            value: start.clone()
        }
    );
    assert_eq!(rt.local(), start, "the added field is gone too");
    assert_eq!(json(&rt, "shared.score"), "9.0");
    assert_eq!(rt.text(find(&rt, "Text", 0), &root), "2 rows, 3");

    // Shared state resets for every viewer; a path with no starting value becomes null.
    assert!(other.sync());
    assert_eq!(json(&other, "shared.score"), "9.0");
    click(&rt, 4 + 2, &root, Value::Null);
    assert_eq!(json(&rt, "shared.score"), "5.0");
    assert!(rt.shared().field("never").is_null() && rt.local().field("never").is_null());
    assert!(other.sync());
    assert_eq!(json(&other, "shared.score"), "5.0");
    assert!(rt.diagnostics().is_empty());
}

#[test]
fn reset_uses_the_starting_values_of_the_current_document() {
    let src = |init: &str| {
        format!(
            "<View local={{{{ {init} }}}}><Button onClick={{set(local.n, 7); set(local.k, 8)}}>x</Button><Button onClick={{reset()}}>y</Button></View>"
        )
    };
    let mut rt = rt_on(&src("n: 1"), MemoryStore::handle());
    let root = Frame::root();
    click(&rt, 0, &root, Value::Null);
    let (next, _) = rt
        .doc()
        .reparse(&src("n: 2, k: 3, m: 4"), &Limits::default());
    rt.set_doc(next);
    assert_eq!(rt.local().to_text(), r#"{"k":8.0,"m":4.0,"n":7.0}"#);
    click(&rt, 1, &root, Value::Null);
    assert_eq!(rt.local().to_text(), r#"{"k":3.0,"m":4.0,"n":2.0}"#);
}
