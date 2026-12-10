// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Requests to the host that are answered later, and the `request` scope a view reads their
//! state from.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{
    DenyAll, Effect, FixtureHost, Frame, Host, HostError, MAX_WAITING, MemoryStore, Runtime, Value,
};

const SRC: &str = r#"<View local={{ rows: [], done: 0, q: "" }}>
  <Button onClick={query("orders", {q: local.q}, local.rows); set(local.done, local.done + 1)}>Load</Button>
  <Button onClick={call("save"); set(local.done, 10); confirm("Again?"); set(local.done, 20)}>Save</Button>
  <Button onClick={query("fast", local.rows); set(local.done, 5)}>Fast</Button>
  <Text>{request.orders.pending ? "Loading" : "Idle"}</Text>
  <Text>{request.orders.error ?? "fine"}</Text>
  <For each={range(0, 40)} as="i"><Button onClick={query(text(i), local.rows)}>N</Button></For>
</View>"#;

fn rt(host: Rc<dyn Host>) -> Runtime {
    Runtime::new(
        Doc::parse(SRC, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn node(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(nth)
        .unwrap()
}

fn press(rt: &Runtime, nth: usize) -> Vec<Effect> {
    rt.dispatch(
        node(rt, "Button", nth),
        "onClick",
        &Frame::root(),
        Value::Null,
    )
}

fn shown(rt: &Runtime) -> (String, String) {
    let t = |n| {
        rt.eval(node(rt, "Text", n), "children", &Frame::root());
        rt.text(node(rt, "Text", n), &Frame::root())
    };
    (t(0), t(1))
}

fn local(rt: &Runtime, field: &str) -> Value {
    rt.get(&["local".into(), field.into()])
}

fn later() -> FixtureHost {
    FixtureHost::default()
        .with_later("orders")
        .with_later("save")
        .with_result("orders", Value::list(vec![Value::Num(1.0)]))
        .with_result("fast", Value::list(vec![Value::Num(7.0)]))
}

#[test]
fn a_request_taken_for_later_is_pending_until_it_is_settled() {
    let rt = rt(Rc::new(later()));
    assert_eq!(shown(&rt), ("Idle".into(), "fine".into()));
    let effects = press(&rt, 0);
    let [Effect::Waiting { request, ticket }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert_eq!(request, "query orders");
    assert_eq!(rt.waiting(), [(*ticket, "query orders".to_string())]);
    assert_eq!(shown(&rt).0, "Loading");
    assert_eq!(local(&rt, "done"), Value::Num(0.0), "the rest waits");

    let effects = rt.settle(
        *ticket,
        Ok(Value::list(vec![Value::Num(1.0), Value::Num(2.0)])),
    );
    assert!(matches!(effects[0], Effect::Host { ok: true, .. }));
    assert!(matches!(effects[1], Effect::Set { .. }));
    assert_eq!(shown(&rt), ("Idle".into(), "fine".into()));
    assert_eq!(local(&rt, "rows").as_list().map(<[Value]>::len), Some(2));
    assert_eq!(local(&rt, "done"), Value::Num(1.0));
    assert!(rt.waiting().is_empty());
    assert!(rt.settle(*ticket, Ok(Value::Null)).is_empty(), "once only");
}

#[test]
fn a_failure_is_readable_and_drops_the_actions_that_waited() {
    let rt = rt(Rc::new(later()));
    let Effect::Waiting { ticket, .. } = press(&rt, 0)[0].clone() else {
        panic!()
    };
    let effects = rt.settle(ticket, Err(HostError::Failed("the server is down".into())));
    assert!(matches!(
        effects.as_slice(),
        [Effect::Host { ok: false, .. }]
    ));
    let (state, error) = shown(&rt);
    assert_eq!(state, "Idle");
    assert!(error.contains("the server is down"), "{error}");
    assert_eq!(local(&rt, "done"), Value::Num(0.0));
    assert!(rt.diagnostics().iter().any(|d| d.code == "action"));
    // The next request clears the error.
    press(&rt, 0);
    assert_eq!(shown(&rt), ("Loading".into(), "fine".into()));
}

#[test]
fn an_answer_at_once_and_a_refusal_at_once_follow_the_same_rules() {
    let rt = rt(Rc::new(later()));
    let effects = press(&rt, 2);
    assert!(matches!(effects[0], Effect::Host { ok: true, .. }));
    assert_eq!(local(&rt, "done"), Value::Num(5.0));
    assert_eq!(
        rt.get(&["request".into(), "fast".into(), "pending".into()]),
        Value::Bool(false)
    );

    let denied = self::rt(Rc::new(DenyAll));
    let effects = press(&denied, 2);
    assert!(matches!(
        effects.as_slice(),
        [Effect::Host { ok: false, .. }]
    ));
    assert_eq!(
        local(&denied, "done"),
        Value::Num(0.0),
        "a failed request stops the list"
    );
    assert!(
        denied
            .get(&["request".into(), "fast".into(), "error".into()])
            .to_text()
            .contains("did not allow")
    );
}

#[test]
fn a_newer_request_of_the_same_name_replaces_the_one_waiting() {
    let host = Rc::new(later());
    let rt = rt(host.clone());
    press(&rt, 0);
    press(&rt, 0);
    let asked = host.asked.borrow().clone();
    assert_eq!(asked.len(), 2);
    assert_eq!(rt.waiting().len(), 1);
    // The first answer comes late and is dropped; the second counts.
    assert!(rt.settle(asked[0].0, Ok(Value::list(vec![]))).is_empty());
    assert_eq!(shown(&rt).0, "Loading");
    rt.settle(asked[1].0, Ok(Value::list(vec![Value::Num(9.0)])));
    assert_eq!(local(&rt, "done"), Value::Num(1.0));
}

#[test]
fn the_actions_that_waited_may_ask_the_reader() {
    let rt = rt(Rc::new(later()));
    let Effect::Waiting { ticket, .. } = press(&rt, 1)[0].clone() else {
        panic!()
    };
    let effects = rt.settle(ticket, Ok(Value::Null));
    assert!(matches!(effects.last(), Some(Effect::Confirm(_))));
    assert_eq!(local(&rt, "done"), Value::Num(10.0));
    rt.answer(true);
    assert_eq!(local(&rt, "done"), Value::Num(20.0));
}

#[test]
fn only_so_many_requests_wait_at_once() {
    let mut host = FixtureHost::default();
    for i in 0..40 {
        host = host.with_later(&i.to_string());
    }
    let rt = rt(Rc::new(host));
    let each = node(&rt, "For", 0);
    let button = node(&rt, "Button", 3);
    let frames = rt.for_frames(each, &Frame::root());
    for f in frames.iter().take(MAX_WAITING) {
        let e = rt.dispatch(button, "onClick", f, Value::Null);
        assert!(matches!(e[0], Effect::Waiting { .. }), "{e:?}");
    }
    let e = rt.dispatch(button, "onClick", &frames[MAX_WAITING], Value::Null);
    assert!(
        matches!(&e[0], Effect::Host { ok: false, message: Some(m), .. } if m.contains("too many"))
    );
    assert_eq!(rt.waiting().len(), MAX_WAITING);
}

#[test]
fn a_request_refused_as_one_too_many_is_cancelled_with_the_host() {
    let mut host = FixtureHost::default();
    for i in 0..40 {
        host = host.with_later(&i.to_string());
    }
    let host = Rc::new(host);
    let rt = rt(host.clone());
    let each = node(&rt, "For", 0);
    let button = node(&rt, "Button", 3);
    let frames = rt.for_frames(each, &Frame::root());
    for f in frames.iter().take(MAX_WAITING) {
        rt.dispatch(button, "onClick", f, Value::Null);
    }
    assert!(host.cancelled.borrow().is_empty());
    let e = rt.dispatch(button, "onClick", &frames[MAX_WAITING], Value::Null);
    assert!(
        matches!(&e[0], Effect::Host { ok: false, message: Some(m), .. } if m.contains("too many"))
    );
    let (ticket, name) = host.asked.borrow().last().cloned().unwrap();
    assert_eq!(name, MAX_WAITING.to_string());
    assert_eq!(*host.cancelled.borrow(), vec![ticket]);
    assert_eq!(rt.waiting().len(), MAX_WAITING);
    assert!(rt.waiting().iter().all(|(t, _)| *t != ticket));
    let state = rt.get(&["request".into(), name.clone()]);
    let Value::Map(m) = state else {
        panic!("{state:?}")
    };
    assert_eq!(m.get("pending"), Some(&Value::Bool(false)));
    assert!(matches!(m.get("error"), Some(Value::Str(s)) if s.contains("too many")));
    // A late answer to the refused ticket changes nothing.
    assert!(rt.settle(ticket, Ok(Value::Null)).is_empty());
}
