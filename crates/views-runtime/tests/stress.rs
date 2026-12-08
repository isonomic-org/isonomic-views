// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Stress tests for the runtime: long sessions of actions, lists at their limit, many viewers
//! of one store and big loops. Cost is measured in evaluations, never on a clock.

use std::rc::Rc;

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
fn a_long_session_of_clicks_keeps_a_flat_cost_and_stays_correct() {
    let rt = rt_on(COUNTER, MemoryStore::handle());
    let mut batches = Vec::new();
    for batch in 0..20 {
        let before = rt.evals();
        for i in 0..500 {
            click(&rt, 0);
            if i % 50 == 49 {
                click(&rt, 1);
            }
            paint(&rt);
        }
        batches.push(rt.evals() - before);
        assert_eq!(rt.state("local.n"), Value::Num(((batch + 1) * 500) as f64));
    }
    eprintln!("batches: {batches:?}, evals {}", rt.evals());
    assert_eq!(rt.state("shared.total"), Value::Num(20_000.0));
    // Every batch repeats the same clicks on a log that is cleared every 50, so every batch
    // after the first costs the same number of evaluations.
    let first = batches[1];
    let last = *batches.last().unwrap();
    assert!(first > 0);
    assert_eq!(first, last, "the session grows in cost: {batches:?}");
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
fn a_loop_at_the_list_limit_paints_with_bounded_work() {
    let src = r#"<View local={{ rows: map(range(500), (i) => { n: i, name: "row " + i, done: i % 3 == 0 }) }}>
  <For each={filter(local.rows, (r) => !r.done)} as="r"><Text>{r.name}: {r.n * 2} {upper(r.name)}</Text></For>
  <Text>{sum(local.rows, (r) => r.n)} {count(local.rows, (r) => r.done)}</Text>
</View>"#;
    let rt = rt_on(src, MemoryStore::handle());
    let before = rt.evals();
    let n = paint(&rt);
    let cold = rt.evals() - before;
    let before = rt.evals();
    for _ in 0..20 {
        assert_eq!(paint(&rt), n);
    }
    let warm = (rt.evals() - before) / 20;
    eprintln!("cold {cold} evals, warm {warm} evals, {n} bytes");
    assert!(n > 1000);
    assert!(cold > 0);
    assert_eq!(
        warm, 0,
        "a repaint of unchanged state should be all cache hits"
    );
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

const LATER: &str = r#"<View local={{ rows: [], done: 0 }}>
  <Button onClick={query("orders", {q: 1}, local.rows); set(local.done, local.done + 1)}>Load</Button>
  <For each={range(0, 40)} as="i"><Button onClick={query(text(i), local.rows)}>N</Button></For>
</View>"#;

fn later_rt(src: &str) -> (Runtime, Rc<views_runtime::FixtureHost>) {
    let mut host = views_runtime::FixtureHost::default().with_later("orders");
    for i in 0..40 {
        host = host.with_later(&i.to_string());
    }
    let host = Rc::new(host);
    let rt = Runtime::new(
        Doc::parse(src, &Limits::default()),
        host.clone(),
        MemoryStore::handle(),
        Limits::default(),
    );
    (rt, host)
}

fn ticket(effects: &[views_runtime::Effect]) -> Option<u64> {
    effects.iter().find_map(|e| match e {
        views_runtime::Effect::Waiting { ticket, .. } => Some(*ticket),
        _ => None,
    })
}

#[test]
fn answers_that_come_late_twice_or_never_are_handled() {
    let (rt, _host) = later_rt(LATER);
    let load = find(&rt, "Button", 0);
    let first = ticket(&rt.dispatch(load, "onClick", &Frame::root(), Value::Null)).expect("waits");
    // A newer request of the same name replaces the first; the first answer is ignored.
    let second = ticket(&rt.dispatch(load, "onClick", &Frame::root(), Value::Null)).expect("waits");
    assert_ne!(first, second);
    assert!(
        rt.settle(first, Ok(Value::list(vec![Value::Num(1.0)])))
            .is_empty()
    );
    assert_eq!(rt.state("local.done"), Value::Num(0.0));
    // Unknown tickets and a second answer to the same ticket do nothing.
    assert!(rt.settle(999_999, Ok(Value::Null)).is_empty());
    assert!(
        !rt.settle(second, Ok(Value::list(vec![Value::Num(2.0)])))
            .is_empty()
    );
    assert!(rt.settle(second, Ok(Value::Null)).is_empty());
    assert_eq!(rt.state("local.done"), Value::Num(1.0));
    assert_eq!(rt.state("local.rows"), Value::list(vec![Value::Num(2.0)]));
}

#[test]
fn at_most_sixteen_requests_wait_at_once() {
    let (rt, _host) = later_rt(LATER);
    let id = find(&rt, "For", 0);
    let frames = rt.for_frames(id, &Frame::root());
    let button = rt.doc().nodes[&id].children[0];
    for f in &frames {
        rt.dispatch(button, "onClick", f, Value::Null);
    }
    let waiting = rt.waiting().len();
    eprintln!("waiting after 40 requests: {waiting}");
    assert!(waiting <= views_runtime::MAX_WAITING, "{waiting} wait");
    // Answering every ticket ever handed out, real or not, is safe.
    for t in 0..200 {
        let _ = rt.settle(t, Err(views_runtime::HostError::Failed("gone".into())));
    }
    assert!(rt.waiting().is_empty());
}

#[test]
fn an_answer_after_the_view_changed_under_it_is_safe() {
    let (mut rt, _host) = later_rt(LATER);
    let load = find(&rt, "Button", 0);
    let t = ticket(&rt.dispatch(load, "onClick", &Frame::root(), Value::Null)).expect("waits");
    // The button and its list are gone from the new source.
    rt.set_doc(Doc::parse(
        "<View local={{ rows: 5 }}><Text>{local.rows}</Text></View>",
        &Limits::default(),
    ));
    let _ = rt.settle(t, Ok(Value::list(vec![])));
    let _ = rt.diagnostics();
    paint(&rt);
}
