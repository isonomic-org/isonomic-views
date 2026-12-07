// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! How a table's rows are sorted and paged, and the frame each row gets: its record and
//! position in scope, a write through it reaching the stored list, and an instance that
//! follows the row rather than the place it is drawn.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{
    DenyAll, Frame, MemoryStore, Page, Runtime, Sort, Value, order, page, page_text,
};

fn rt(src: &str) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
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

fn rec(pairs: &[(&str, Value)]) -> Value {
    Value::Map(std::sync::Arc::new(
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(),
    ))
}

fn by(key: &str, desc: bool) -> Sort {
    Sort {
        key: key.into(),
        desc,
    }
}

#[test]
fn a_sort_prop_reads_a_key_and_a_direction() {
    assert_eq!(Sort::parse("price"), Some(by("price", false)));
    assert_eq!(Sort::parse(" -price "), Some(by("price", true)));
    assert_eq!(Sort::parse("+name"), Some(by("name", false)));
    assert_eq!(Sort::parse(""), None);
    assert_eq!(Sort::parse("-"), None);
    assert_eq!(Sort::parse("  "), None);
}

#[test]
fn a_header_click_goes_up_then_down_then_off() {
    let up = Sort::next(None, "a");
    assert_eq!(up, Some(by("a", false)));
    let down = Sort::next(up.as_ref(), "a");
    assert_eq!(down, Some(by("a", true)));
    assert_eq!(Sort::next(down.as_ref(), "a"), None);
    // Another column starts again from up.
    assert_eq!(Sort::next(down.as_ref(), "b"), Some(by("b", false)));
}

#[test]
fn numbers_dates_and_text_sort_by_what_they_are() {
    let rows: Vec<Value> = [3.0, 10.0, -1.0, 2.5]
        .iter()
        .map(|n| rec(&[("n", Value::Num(*n))]))
        .collect();
    assert_eq!(order(&rows, Some(&by("n", false))), vec![2, 3, 0, 1]);
    assert_eq!(order(&rows, Some(&by("n", true))), vec![1, 0, 3, 2]);
    assert_eq!(order(&rows, None), vec![0, 1, 2, 3]);

    let days: Vec<Value> = [20_000, 19_000, 21_000]
        .iter()
        .map(|d| rec(&[("d", Value::Date(*d))]))
        .collect();
    assert_eq!(order(&days, Some(&by("d", false))), vec![1, 0, 2]);

    // Text that starts with a `YYYY-MM-DD` day sorts as that day among date values, and
    // the text breaks ties on the same day. Other text stays text and comes after.
    let mixed = [
        Value::str("2024-12-31T09:00"),
        Value::Date(19_000), // 2022-01-08
        Value::str("2023-06-01"),
        Value::str("soon"),
        Value::str("2024-12-31T08:00"),
        Value::Date(20_000), // 2024-10-04
    ];
    let mixed: Vec<Value> = mixed.iter().map(|d| rec(&[("d", d.clone())])).collect();
    assert_eq!(order(&mixed, Some(&by("d", false))), vec![1, 2, 5, 4, 0, 3]);
    assert_eq!(order(&mixed, Some(&by("d", true))), vec![3, 0, 4, 5, 2, 1]);

    // Text ignores case, and numbers inside text go by size.
    let names: Vec<Value> = ["item 10", "Item 9", "apple", "Banana", "item 9"]
        .iter()
        .map(|s| rec(&[("s", Value::str(s))]))
        .collect();
    assert_eq!(order(&names, Some(&by("s", false))), vec![2, 3, 1, 4, 0]);
}

#[test]
fn rows_without_a_value_come_last_both_ways_and_ties_keep_their_order() {
    let rows = vec![
        rec(&[("n", Value::Num(2.0))]),
        rec(&[]),
        rec(&[("n", Value::Num(1.0))]),
        rec(&[("n", Value::str(" "))]),
        rec(&[("n", Value::Num(2.0))]),
        Value::Num(7.0),
        rec(&[("n", Value::Num(f64::NAN))]),
    ];
    assert_eq!(
        order(&rows, Some(&by("n", false))),
        vec![2, 0, 4, 1, 3, 5, 6]
    );
    assert_eq!(
        order(&rows, Some(&by("n", true))),
        vec![0, 4, 2, 1, 3, 5, 6]
    );
    // A key no row has leaves the order alone.
    assert_eq!(
        order(&rows, Some(&by("nothing", false))),
        (0..rows.len()).collect::<Vec<_>>()
    );
}

#[test]
fn mixed_kinds_sort_in_a_fixed_order() {
    let rows: Vec<Value> = [
        Value::str("b"),
        Value::Num(1.0),
        Value::Bool(true),
        Value::Date(5),
    ]
    .into_iter()
    .map(|v| rec(&[("v", v)]))
    .collect();
    assert_eq!(order(&rows, Some(&by("v", false))), vec![2, 1, 3, 0]);
}

#[test]
fn pages_cover_every_row_once_and_clamp() {
    let p = page(42, 10, 0);
    assert_eq!(
        p,
        Page {
            start: 0,
            end: 10,
            page: 0,
            pages: 5
        }
    );
    assert_eq!(page_text(&p, 42), "1–10 of 42");
    let last = page(42, 10, 4);
    assert_eq!((last.start, last.end), (40, 42));
    assert_eq!(page_text(&last, 42), "41–42 of 42");
    // Past the end is the last page; no size is one page of everything.
    assert_eq!(page(42, 10, 99), last);
    assert_eq!(page(42, 0, 3).end, 42);
    assert_eq!(page(0, 10, 2).pages, 1);
    assert_eq!(page_text(&page(0, 10, 0), 0), "0 of 0");
    assert_eq!(page(10, 10, 1).pages, 1);
    let mut seen = Vec::new();
    for i in 0..5 {
        let p = page(42, 10, i);
        seen.extend(p.start..p.end);
    }
    assert_eq!(seen, (0..42).collect::<Vec<_>>());
}

const SRC: &str = r#"<View version="0.1" shared={{ todos: [{id: "a", title: "One", done: false}, {id: "b", title: "Two", done: false}, {id: "c", title: "Three", done: true}] }}>
  <Table rows={shared.todos} key={row.id} onRowClick={set(row.done, !row.done)}>
    <Column key="title" />
    <Column label="Done"><Button onClick={set(row.done, true)}>Done</Button></Column>
  </Table>
  <Table rows={shared.todos} as="t" index="n"><Column key="title" /></Table>
</View>"#;

#[test]
fn each_row_gets_its_record_and_position() {
    let rt = rt(SRC);
    let t = node(&rt, "Table", 0);
    let frames = rt.row_frames(t, &Frame::root());
    assert_eq!(frames.len(), 3);
    assert_eq!(
        frames[1].var("row").map(|r| r.field("title")),
        Some(Value::str("Two"))
    );
    assert_eq!(frames[2].var("index"), Some(&Value::Num(2.0)));
    // `as` and `index` rename them.
    let other = rt.row_frames(node(&rt, "Table", 1), &Frame::root());
    assert_eq!(
        other[0].var("t").map(|r| r.field("id")),
        Some(Value::str("a"))
    );
    assert_eq!(other[0].var("n"), Some(&Value::Num(0.0)));
    assert!(other[0].var("row").is_none());
}

#[test]
fn a_write_through_the_row_reaches_the_stored_list() {
    let rt = rt(SRC);
    let t = node(&rt, "Table", 0);
    let frames = rt.row_frames(t, &Frame::root());
    let button = node(&rt, "Button", 0);
    rt.dispatch(button, "onClick", &frames[1], Value::Null);
    let done =
        |rt: &Runtime, i: &str| rt.get(&["shared".into(), "todos".into(), i.into(), "done".into()]);
    assert_eq!(done(&rt, "1"), Value::Bool(true));
    assert_eq!(done(&rt, "0"), Value::Bool(false));
    // The row click flips the row it was given.
    let frames = rt.row_frames(t, &Frame::root());
    rt.dispatch(t, "onRowClick", &frames[2], Value::Null);
    assert_eq!(done(&rt, "2"), Value::Bool(false));
}

#[test]
fn a_row_keeps_its_instance_when_rows_move() {
    let rt = rt(SRC);
    let t = node(&rt, "Table", 0);
    let before = rt.row_frames(t, &Frame::root());
    let b = before[1].inst.clone();
    // Put a new row first: with `key`, row "b" keeps its instance at its new position.
    let todos = rt.get(&["shared".into(), "todos".into()]);
    let mut list = todos.as_list().unwrap().to_vec();
    list.insert(
        0,
        rec(&[("id", Value::str("z")), ("title", Value::str("New"))]),
    );
    rt.set(&["shared".into(), "todos".into()], Value::list(list))
        .expect("set");
    let after = rt.row_frames(t, &Frame::root());
    assert_eq!(after[2].inst, b);
    assert_ne!(after[1].inst, b);
    // Not a list: no rows.
    let rt2 = self::rt(r#"<View version="0.1"><Table rows={5}><Column key="a" /></Table></View>"#);
    assert!(
        rt2.row_frames(node(&rt2, "Table", 0), &Frame::root())
            .is_empty()
    );
}

#[test]
fn a_key_that_is_missing_or_repeated_still_gives_each_row_its_own_stable_instance() {
    let src = r#"<View version="0.1" shared={{ rows: [
  {id: "a", g: "x"}, {id: "b", g: "x"}, {id: "c", g: "y"}
] }}>
  <Table rows={shared.rows} key={row.nope}><Column key="id" /></Table>
  <Table rows={shared.rows} key={row.g}><Column key="id" /></Table>
  <Table rows={shared.rows}><Column key="id" /></Table>
</View>"#;
    let rt = rt(src);
    let insts = |rt: &Runtime, nth: usize| -> Vec<_> {
        rt.row_frames(node(rt, "Table", nth), &Frame::root())
            .into_iter()
            .map(|f| f.inst)
            .collect()
    };
    for nth in 0..3 {
        let a = insts(&rt, nth);
        let mut b = a.clone();
        b.sort();
        b.dedup();
        assert_eq!(b.len(), 3, "table {nth}: {a:?}");
        // The same rows give the same instances on every evaluation.
        assert_eq!(insts(&rt, nth), a, "table {nth}");
    }
    // With a repeated key, the row with the unrepeated key keeps its instance when another
    // row with a repeated key is removed.
    let before = insts(&rt, 1);
    let rows = rt.get(&["shared".into(), "rows".into()]);
    let mut list = rows.as_list().unwrap().to_vec();
    list.remove(1);
    rt.set(&["shared".into(), "rows".into()], Value::list(list))
        .expect("set");
    let after = insts(&rt, 1);
    assert_eq!(
        (after[0].clone(), after[1].clone()),
        (before[0].clone(), before[2].clone())
    );
}

#[test]
fn a_frame_gives_its_row_whatever_it_is_called() {
    let rt = rt(SRC);
    let frames = rt.row_frames(node(&rt, "Table", 1), &Frame::root());
    assert_eq!(
        frames[0].item().map(|r| r.field("id")),
        Some(Value::str("a"))
    );
    assert_eq!(Frame::root().item(), None);
}
