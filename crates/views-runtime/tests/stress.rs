// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Stress tests for the runtime: long sessions of actions, lists at their limit, many viewers
//! of one store and big loops. Time bounds are generous and only catch blow-ups.

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime, SharedHandle, Value};

fn rt_on(src: &str, store: SharedHandle) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        store,
        Limits::default(),
    )
}

fn find(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(nth)
        .unwrap_or_else(|| panic!("no {tag} #{nth}"))
}

fn click(rt: &Runtime, nth: usize) {
    rt.dispatch(
        find(rt, "Button", nth),
        "onClick",
        &Frame::root(),
        Value::Null,
    );
}

/// Every text shown under the root, as a renderer would ask for it, loops included.
fn paint(rt: &Runtime) -> usize {
    fn walk(rt: &Runtime, id: NodeId, frame: &Frame, n: &mut usize) {
        let node = &rt.doc().nodes[&id];
        if node.tag == "Text" {
            *n += rt.text(id, frame).len();
        }
        if node.tag == "For" {
            for f in rt.for_frames(id, frame) {
                for c in &node.children {
                    walk(rt, *c, &f, n);
                }
            }
            return;
        }
        for c in &node.children {
            walk(rt, *c, frame, n);
        }
    }
    let mut n = 0;
    if let Some(root) = rt.doc().root {
        walk(rt, root, &Frame::root(), &mut n);
    }
    n
}

const COUNTER: &str = r#"<View local={{ n: 0, log: [] }} shared={{ total: 0 }}>
  <Text>Count {local.n}, total {shared.total}, items {len(local.log)}</Text>
  <Button onClick={set(local.n, local.n + 1); set(shared.total, shared.total + 2); append(local.log, local.n)}>Add</Button>
  <Button onClick={set(local.log, [])}>Clear</Button>
  <For each={local.log} as="x"><Text>{x * 2}</Text></For>
</View>"#;

#[test]
fn a_long_session_of_clicks_stays_fast_and_correct() {
    let rt = rt_on(COUNTER, MemoryStore::handle());
    let mut batches = Vec::new();
    for batch in 0..20 {
        let t = Instant::now();
        for i in 0..500 {
            click(&rt, 0);
            if i % 50 == 49 {
                click(&rt, 1);
            }
            paint(&rt);
        }
        batches.push(t.elapsed());
        assert_eq!(rt.state("local.n"), Value::Num(((batch + 1) * 500) as f64));
    }
    eprintln!("batches: {batches:?}, evals {}", rt.evals());
    assert_eq!(rt.state("shared.total"), Value::Num(20_000.0));
    let first = batches[1].max(Duration::from_millis(1));
    let last = *batches.last().unwrap();
    assert!(
        last < first * 4,
        "the session slows down: {first:?} then {last:?}"
    );
}

#[test]
fn appending_past_the_list_limit_is_refused_and_reported() {
    let rt = rt_on(COUNTER, MemoryStore::handle());
    for _ in 0..(Limits::default().max_list + 50) {
        click(&rt, 0);
    }
    let len = match rt.state("local.log") {
        Value::List(l) => l.len(),
        v => panic!("log is {v:?}"),
    };
    eprintln!("log length {len}");
    assert!(len <= Limits::default().max_list, "list grew to {len}");
    paint(&rt);
}

#[test]
fn a_hundred_viewers_of_one_store_agree() {
    let store = MemoryStore::handle();
    let viewers: Vec<Runtime> = (0..100).map(|_| rt_on(COUNTER, store.clone())).collect();
    for (i, rt) in viewers.iter().enumerate() {
        if i % 3 == 0 {
            click(rt, 0);
        }
    }
    let clicks = viewers.len().div_ceil(3) as f64;
    for rt in &viewers {
        assert_eq!(rt.state("shared.total"), Value::Num(clicks * 2.0));
        let t = rt.text(find(rt, "Text", 0), &Frame::root());
        assert!(t.contains(&format!("total {}", clicks * 2.0)), "{t}");
    }
}

#[test]
fn a_loop_at_the_list_limit_paints_quickly() {
    let src = r#"<View local={{ rows: map(range(500), (i) => { n: i, name: "row " + i, done: i % 3 == 0 }) }}>
  <For each={filter(local.rows, (r) => !r.done)} as="r"><Text>{r.name}: {r.n * 2} {upper(r.name)}</Text></For>
  <Text>{sum(local.rows, (r) => r.n)} {count(local.rows, (r) => r.done)}</Text>
</View>"#;
    let rt = rt_on(src, MemoryStore::handle());
    let t = Instant::now();
    let n = paint(&rt);
    let cold = t.elapsed();
    let t = Instant::now();
    for _ in 0..20 {
        paint(&rt);
    }
    let warm = t.elapsed() / 20;
    eprintln!("cold {cold:?}, warm {warm:?}, {n} bytes");
    assert!(n > 1000);
    assert!(cold < Duration::from_secs(2), "cold paint {cold:?}");
    assert!(warm < Duration::from_millis(200), "warm paint {warm:?}");
}

#[test]
fn set_state_by_path_survives_hostile_paths() {
    let rt = rt_on(COUNTER, MemoryStore::handle());
    for p in [
        "",
        ".",
        "..",
        "local.",
        ".local",
        "local..n",
        "data.x",
        "request.x",
        "local.n.deeper",
        "local.log.5",
        "local.log[0]",
        "shared.__proto__",
        "$clock",
        "local.🙂",
        "local.a.b.c.d.e.f",
    ] {
        let _ = rt.set_state(p, Value::Num(1.0));
        let _ = rt.state(p);
    }
    paint(&rt);
    let _ = rt.set_state(
        "local.deep",
        Value::from_json(&serde_json::json!([[[[[[[[[[1]]]]]]]]]])),
    );
    paint(&rt);
}

#[test]
fn reload_data_in_a_loop_keeps_state() {
    let rt = rt_on(COUNTER, MemoryStore::handle());
    click(&rt, 0);
    for _ in 0..10_000 {
        rt.reload_data(None);
        rt.reload_data(Some("orders"));
    }
    assert_eq!(rt.state("local.n"), Value::Num(1.0));
}
