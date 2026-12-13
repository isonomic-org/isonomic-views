// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Loops at their edges: `each` that is not a list, nested loops that reuse names, removing
//! the first row, and a table's rows past the list limit.

use std::rc::Rc;

use views_ir::{Diagnostic, Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime, Value};

fn runtime_limited(src: &str, limits: Limits) -> Runtime {
    Runtime::new(
        Doc::parse(src, &limits),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        limits,
    )
}

fn runtime(src: &str) -> Runtime {
    runtime_limited(src, Limits::default())
}

fn find(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(nth)
        .expect("node")
}

fn found(rt: &Runtime) -> Vec<Diagnostic> {
    rt.diagnostics()
}

/// Given `each` that is a record, a number or a text, when the rows are built, then there are
/// none and one `bad-value` warning names `each` and how to loop; null (data still loading)
/// says nothing.
#[test]
fn each_that_is_not_a_list_is_reported() {
    for (each, kind) in [("{a: 1}", "record"), ("3", "number"), (r#""abc""#, "text")] {
        let rt = runtime(&format!(
            r#"<View><For each={{{each}}}><Text>x</Text></For></View>"#
        ));
        assert!(
            rt.for_frames(find(&rt, "For", 0), &Frame::root())
                .is_empty()
        );
        let d = found(&rt);
        assert_eq!(d.len(), 1, "{each}: {d:?}");
        assert_eq!(d[0].code, "bad-value");
        assert_eq!(
            d[0].message,
            format!("each: a {kind} is not a list; nothing is repeated")
        );
        assert!(d[0].hint.as_deref().is_some_and(|h| h.contains("keys(r)")));
    }
    let rt = runtime(r#"<View><For each={null}><Text>x</Text></For></View>"#);
    rt.for_frames(find(&rt, "For", 0), &Frame::root());
    assert!(found(&rt).is_empty());
}

/// Given `each` that is a record and then, after an edit of state, a list, when the rows are
/// built again, then the warning is gone.
#[test]
fn the_warning_goes_when_each_is_a_list_again() {
    let rt = runtime(
        r#"<View local={{ xs: {a: 1} }}><For each={local.xs}><Text>x</Text></For><Button onClick={set(local.xs, [1, 2])}>x</Button></View>"#,
    );
    let each = find(&rt, "For", 0);
    rt.for_frames(each, &Frame::root());
    assert_eq!(found(&rt).len(), 1);
    rt.dispatch(
        find(&rt, "Button", 0),
        "onClick",
        &Frame::root(),
        Value::Null,
    );
    assert_eq!(rt.for_frames(each, &Frame::root()).len(), 2);
    assert!(found(&rt).is_empty(), "{:?}", found(&rt));
}

/// Given two nested loops that both use the default `item`, when an inner row is built, then
/// the inner name hides the outer one and an outer `as` name stays reachable.
#[test]
fn nested_loops_shadow_names() {
    let rt = runtime(
        r#"<View><For each={[1, 2]} as="o"><For each={["x", "y"]}><Text>{o}{item}</Text></For></For></View>"#,
    );
    let (outer, inner, text) = (
        find(&rt, "For", 0),
        find(&rt, "For", 1),
        find(&rt, "Text", 0),
    );
    let got: Vec<String> = rt
        .for_frames(outer, &Frame::root())
        .iter()
        .flat_map(|f| rt.for_frames(inner, f))
        .map(|f| rt.text(text, &f))
        .collect();
    assert_eq!(got, ["1x", "1y", "2x", "2y"]);
}

/// Given a stored list and a `remove` of its first item, when the rows are built again, then
/// the old second row is now the first, with what was typed into it.
#[test]
fn removing_the_first_row_moves_the_second_up() {
    let rt = runtime(
        r#"<View local={{ ts: [{t: "a"}, {t: "b"}] }}><For each={local.ts} as="r"><TextField bind={r.t} /></For><Button onClick={remove(local.ts, 0)}>x</Button></View>"#,
    );
    let field = find(&rt, "TextField", 0);
    let frames = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    rt.write_bind(field, &frames[1], Value::str("typed"))
        .expect("bind");
    rt.dispatch(
        find(&rt, "Button", 0),
        "onClick",
        &Frame::root(),
        Value::Null,
    );
    let frames = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    assert_eq!(frames.len(), 1);
    assert_eq!(rt.eval(field, "bind", &frames[0]), Value::str("typed"));
}

/// Given a list limit of 20 and a table given 30 stored rows, when its rows are built, then
/// 20 come back with the count of all 30, and the `limit-list` warning says rows and how to
/// page them.
#[test]
fn a_table_past_the_list_limit_says_how_to_page() {
    let limits = Limits::default().with_max_list(20);
    // A list over the limit does not build in the view, so the store holds it already.
    let store = MemoryStore::handle();
    let rows = (0..30)
        .map(|i| Value::map([("n".to_string(), Value::Num(f64::from(i)))].into()))
        .collect();
    store
        .borrow_mut()
        .set(&["rows".to_string()], Value::list(rows));
    let src = r#"<View shared={{ rows: [] }}><Table rows={shared.rows} /></View>"#;
    let rt = Runtime::new(Doc::parse(src, &limits), Rc::new(DenyAll), store, limits);
    let (frames, cut) = rt.row_items(find(&rt, "Table", 0), &Frame::root());
    assert_eq!((frames.len(), cut), (20, Some(30)));
    let d = found(&rt);
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].code, "limit-list");
    assert_eq!(d[0].message, "only the first 20 rows are shown");
    assert!(d[0].hint.as_deref().is_some_and(|h| h.contains("pageSize")));
}

/// Given a table whose rows are made past the list limit by an expression, when its rows are
/// built, then the evaluation error says how to page.
#[test]
fn rows_made_past_the_list_limit_say_how_to_page() {
    let limits = Limits::default().with_max_list(20);
    let rt = runtime_limited(
        r#"<View><Table rows={map(range(21), i => {n: i})} /></View>"#,
        limits,
    );
    rt.row_items(find(&rt, "Table", 0), &Frame::root());
    let d = found(&rt);
    assert!(
        d.iter().any(|d| d.message.contains("list limit")
            && d.hint.as_deref().is_some_and(|h| h.contains("pageSize"))),
        "{d:?}"
    );
}
