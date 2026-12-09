// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The end of a request's life before its answer: a timeout set by the host, and cancelling,
//! by an action or by the node that started it leaving the view.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{ACTIONS, Effect, FixtureHost, Frame, MemoryStore, Runtime, Value};

const SRC: &str = r#"<View local={{ rows: [], done: 0 }}>
  <Button onClick={query("orders", local.rows); set(local.done, 1)}>Load</Button>
  <Button onClick={cancel("orders"); set(local.done, 7)}>Stop</Button>
  <Button onClick={query("other", local.rows)}>Other</Button>
</View>"#;

/// `SRC` without the first button: the node that started `orders` has left the view.
const WITHOUT_LOAD: &str = r#"<View local={{ rows: [], done: 0 }}>
  <Button onClick={cancel("orders"); set(local.done, 7)}>Stop</Button>
  <Button onClick={query("other", local.rows)}>Other</Button>
</View>"#;

/// `SRC` with one more line of text at the end: nothing that waits has left.
const WITH_MORE: &str = r#"<View local={{ rows: [], done: 0 }}>
  <Button onClick={query("orders", local.rows); set(local.done, 1)}>Load</Button>
  <Button onClick={cancel("orders"); set(local.done, 7)}>Stop</Button>
  <Button onClick={query("other", local.rows)}>Other</Button>
  <Text>More</Text>
</View>"#;

fn host() -> Rc<FixtureHost> {
    Rc::new(
        FixtureHost::default()
            .with_later("orders")
            .with_later("other")
            .with_time(1_000_000.0, 0),
    )
}

fn rt(host: Rc<FixtureHost>) -> Runtime {
    Runtime::new(
        Doc::parse(SRC, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

/// The map after an edit of the source to `src`, IDs kept as streaming and edits keep them.
fn edited(rt: &Runtime, src: &str) -> Doc {
    rt.doc().reparse(src, &Limits::default()).0
}

fn button(rt: &Runtime, nth: usize) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == "Button")
        .nth(nth)
        .expect("button")
}

fn press(rt: &Runtime, nth: usize) -> Vec<Effect> {
    rt.dispatch(button(rt, nth), "onClick", &Frame::root(), Value::Null)
}

fn req(rt: &Runtime, name: &str, field: &str) -> Value {
    rt.get(&["request".into(), name.into(), field.into()])
}

fn done(rt: &Runtime) -> Value {
    rt.get(&["local".into(), "done".into()])
}

fn ticket(effects: &[Effect]) -> u64 {
    match effects.first() {
        Some(Effect::Waiting { ticket, .. }) => *ticket,
        other => panic!("not waiting: {other:?}"),
    }
}

/// Given a host timeout of 5 seconds and a waiting `query orders`, when host time moves 6
/// seconds and a frame starts, then the request stops waiting, `request.orders.error` says it
/// timed out, `pending` is false and the rest does not run.
#[test]
fn a_request_past_the_host_timeout_fails_with_a_readable_error() {
    let host = host();
    let rt = rt(host.clone());
    rt.set_request_timeout(Some(5.0));
    rt.tick();
    press(&rt, 0);
    host.advance(6.0);
    rt.tick();
    assert!(rt.waiting().is_empty());
    assert_eq!(req(&rt, "orders", "pending"), Value::Bool(false));
    assert!(req(&rt, "orders", "error").to_text().contains("timed out"));
    assert_eq!(done(&rt), Value::Num(0.0));
}

/// Given a host timeout of 5 seconds, when host time moves 4 seconds, then the request still
/// waits and a settle then runs the rest.
#[test]
fn a_request_inside_the_timeout_still_waits() {
    let host = host();
    let rt = rt(host.clone());
    rt.set_request_timeout(Some(5.0));
    rt.tick();
    let t = ticket(&press(&rt, 0));
    host.advance(4.0);
    rt.tick();
    assert_eq!(req(&rt, "orders", "pending"), Value::Bool(true));
    rt.settle(t, Ok(Value::list(vec![])));
    assert_eq!(done(&rt), Value::Num(1.0));
}

/// Given a request that timed out, when its answer arrives late, then it is ignored like the
/// answer to a replaced request and the error stays.
#[test]
fn a_late_answer_after_a_timeout_is_ignored() {
    let host = host();
    let rt = rt(host.clone());
    rt.set_request_timeout(Some(5.0));
    rt.tick();
    let t = ticket(&press(&rt, 0));
    host.advance(10.0);
    rt.tick();
    assert!(rt.settle(t, Ok(Value::list(vec![]))).is_empty());
    assert_eq!(done(&rt), Value::Num(0.0));
    assert!(!req(&rt, "orders", "error").is_null());
}

/// Given timeouts from half a second to a minute and moves of the clock around each, when a
/// frame starts, then a request has timed out exactly when the time moved is at least the
/// timeout.
#[test]
fn a_request_times_out_exactly_when_its_time_is_up() {
    for timeout in [0.5, 1.0, 5.0, 30.0, 60.0] {
        for moved in [timeout - 0.25, timeout, timeout + 0.25] {
            let host = host();
            let rt = rt(host.clone());
            rt.set_request_timeout(Some(timeout));
            rt.tick();
            press(&rt, 0);
            host.advance(moved);
            rt.tick();
            let out = rt.waiting().is_empty();
            assert_eq!(out, moved >= timeout, "timeout {timeout}, moved {moved}");
        }
    }
}

/// Given a 5 second timeout and two requests started 3 seconds apart, when 6 seconds have
/// passed since the first, then only the first timed out, because each counts from its own
/// start.
#[test]
fn each_request_counts_its_timeout_from_its_own_start() {
    let host = host();
    let rt = rt(host.clone());
    rt.set_request_timeout(Some(5.0));
    rt.tick();
    press(&rt, 0);
    host.advance(3.0);
    rt.tick();
    press(&rt, 2);
    host.advance(3.0);
    rt.tick();
    let names: Vec<String> = rt.waiting().into_iter().map(|w| w.1).collect();
    assert_eq!(names, ["query other"]);
}

/// Given a waiting `query orders`, when a list runs `cancel("orders")`, then nothing waits,
/// `request.orders` is neither pending nor failed, the rest of that list runs, and a late
/// answer is ignored.
#[test]
fn cancel_stops_a_waiting_request_and_its_rest() {
    let rt = rt(host());
    let t = ticket(&press(&rt, 0));
    let effects = press(&rt, 1);
    assert!(
        !effects.iter().any(|e| matches!(e, Effect::Error(_))),
        "{effects:?}"
    );
    assert!(rt.waiting().is_empty());
    assert_eq!(req(&rt, "orders", "pending"), Value::Bool(false));
    assert!(req(&rt, "orders", "error").is_null());
    assert_eq!(done(&rt), Value::Num(7.0));
    assert!(rt.settle(t, Ok(Value::list(vec![]))).is_empty());
    assert_eq!(done(&rt), Value::Num(7.0));
}

/// Given nothing waiting, when a list runs `cancel("orders")`, then it is no error and the list
/// goes on.
#[test]
fn cancelling_what_does_not_wait_is_no_error() {
    let rt = rt(host());
    press(&rt, 1);
    assert!(rt.diagnostics().is_empty(), "{:?}", rt.diagnostics());
    assert_eq!(done(&rt), Value::Num(7.0));
}

/// Given a request started by a button, when an edit removes that button, then the request
/// stops waiting and its late answer runs nothing.
#[test]
fn a_request_ends_when_the_node_that_started_it_leaves() {
    let host = host();
    let mut rt = rt(host.clone());
    let t = ticket(&press(&rt, 0));
    rt.set_doc(edited(&rt, WITHOUT_LOAD));
    assert!(rt.waiting().is_empty(), "{:?}", rt.waiting());
    assert_eq!(req(&rt, "orders", "pending"), Value::Bool(false));
    assert!(rt.settle(t, Ok(Value::list(vec![]))).is_empty());
    assert_eq!(done(&rt), Value::Num(0.0));
}

/// Given a request started by a button, when an edit removes that button and the next frame
/// starts, then the host heard the ticket through `Host::cancel` and no effect names it: only
/// `cancel` and a timeout give `Effect::Cancelled`.
#[test]
fn a_request_whose_node_left_gives_no_effect() {
    let host = host();
    let mut rt = rt(host.clone());
    rt.set_request_timeout(Some(5.0));
    rt.tick();
    let t = ticket(&press(&rt, 0));
    rt.set_doc(edited(&rt, WITHOUT_LOAD));
    assert_eq!(*host.cancelled.borrow(), [t]);
    host.advance(10.0);
    let effects = rt.tick();
    assert!(
        !effects
            .iter()
            .any(|e| matches!(e, Effect::Cancelled { .. })),
        "{effects:?}"
    );
    assert_eq!(*host.cancelled.borrow(), [t], "heard once");
}

/// Given a request started by a button, when an edit adds text but keeps that button, then the
/// request still waits and its answer runs the rest.
#[test]
fn an_edit_that_keeps_the_node_keeps_the_request() {
    let host = host();
    let mut rt = rt(host.clone());
    let t = ticket(&press(&rt, 0));
    rt.set_doc(edited(&rt, WITH_MORE));
    assert_eq!(rt.waiting().len(), 1);
    rt.settle(t, Ok(Value::list(vec![])));
    assert_eq!(done(&rt), Value::Num(1.0));
}

/// Given the list of actions a view may use, when it is read, then it names `cancel`.
#[test]
fn the_action_list_names_cancel() {
    assert!(ACTIONS.iter().any(|a| a.0 == "cancel"));
}

/// Given a waiting request, when it is cancelled, times out or its node leaves, then the host
/// hears its ticket once, and for a cancel and a timeout the effect names it.
#[test]
fn the_host_hears_of_every_request_that_stopped_waiting() {
    let host = host();
    let rt = rt(host.clone());
    let t = ticket(&press(&rt, 0));
    let effects = press(&rt, 1);
    assert_eq!(
        effects.first(),
        Some(&Effect::Cancelled {
            requests: vec![(t, "query orders".into())]
        })
    );
    rt.set_request_timeout(Some(5.0));
    rt.tick();
    let t2 = ticket(&press(&rt, 2));
    host.advance(5.0);
    let effects = rt.tick();
    assert_eq!(
        effects,
        [Effect::Cancelled {
            requests: vec![(t2, "query other".into())]
        }]
    );
    let mut rt = rt;
    let t3 = ticket(&press(&rt, 0));
    rt.set_doc(edited(&rt, WITHOUT_LOAD));
    assert_eq!(*host.cancelled.borrow(), [t, t2, t3]);
}

/// Given a timeout that is not a positive number, when it is set, then there is none.
#[test]
fn a_timeout_that_is_not_a_positive_number_is_none() {
    let rt = rt(host());
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        rt.set_request_timeout(Some(bad));
        assert_eq!(rt.request_timeout(), None);
    }
}

/// Given a 5 second timeout and a request that began while the host gave no time, when the
/// host starts giving a time and then 6 seconds pass, then the request times out, counted
/// from the first tick that had a time.
#[test]
fn a_request_begun_without_a_clock_times_out_once_there_is_one() {
    let host = host();
    let at = host.time.get();
    host.time.set(None);
    let rt = rt(host.clone());
    rt.set_request_timeout(Some(5.0));
    press(&rt, 0);
    rt.tick();
    assert_eq!(rt.waiting().len(), 1);
    host.time.set(at);
    rt.tick();
    host.advance(4.0);
    rt.tick();
    assert_eq!(rt.waiting().len(), 1);
    host.advance(2.0);
    rt.tick();
    assert!(rt.waiting().is_empty());
    assert!(req(&rt, "orders", "error").to_text().contains("timed out"));
}

const ROWS: &str = r#"<View local={{ xs: ["a", "b"], done: 0 }}>
  <For each={local.xs} as="x"><Button onClick={query("orders", local.rows); set(local.done, 1)}>{x}</Button></For>
</View>"#;

/// Given a request started from a row of a `For`, when that row is taken out of the list,
/// then the request still waits, since it belongs to the button in the template, and its
/// answer runs the rest.
#[test]
fn a_request_from_a_removed_row_keeps_waiting() {
    let host = host();
    let rt = Runtime::new(
        Doc::parse(ROWS, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    );
    let each = rt
        .doc()
        .preorder()
        .into_iter()
        .find(|id| rt.doc().nodes[id].tag == "For")
        .expect("for");
    let frames = rt.for_frames(each, &Frame::root());
    let t = ticket(&rt.dispatch(button(&rt, 0), "onClick", &frames[1], Value::Null));
    rt.set(
        &["local".into(), "xs".into()],
        Value::list(vec![Value::str("a")]),
    )
    .expect("set");
    assert_eq!(rt.for_frames(each, &Frame::root()).len(), 1);
    assert_eq!(rt.waiting().len(), 1);
    rt.settle(t, Ok(Value::list(vec![])));
    assert_eq!(done(&rt), Value::Num(1.0));
}

fn action_warnings(rt: &Runtime) -> Vec<String> {
    rt.diagnostics()
        .into_iter()
        .filter(|d| d.code == "action")
        .map(|d| d.message)
        .collect()
}

/// Given a request that timed out and left a "timed out" warning on its button, when the
/// button is pressed again and that answer comes in time, then the warning is gone and the
/// rest runs; a second timeout puts it back.
#[test]
fn a_later_success_clears_a_timeout_warning() {
    let host = host();
    let rt = rt(host.clone());
    rt.set_request_timeout(Some(5.0));
    rt.tick();
    press(&rt, 0);
    host.advance(6.0);
    rt.tick();
    let w = action_warnings(&rt);
    assert!(w.len() == 1 && w[0].contains("timed out"), "{w:?}");
    let t = ticket(&press(&rt, 0));
    rt.settle(t, Ok(Value::list(vec![])));
    assert!(
        action_warnings(&rt).is_empty(),
        "{:?}",
        action_warnings(&rt)
    );
    assert!(req(&rt, "orders", "error").is_null());
    assert_eq!(done(&rt), Value::Num(1.0));
    press(&rt, 0);
    host.advance(6.0);
    rt.tick();
    assert_eq!(action_warnings(&rt).len(), 1);
}

/// Given a request that is the last action of its list (nothing waits on its answer), when
/// an edit removes the button that started it, then it stops waiting too and the host hears
/// its ticket.
#[test]
fn a_request_with_nothing_after_it_ends_when_its_node_leaves() {
    const WITHOUT_OTHER: &str = r#"<View local={{ rows: [], done: 0 }}>
  <Button onClick={query("orders", local.rows); set(local.done, 1)}>Load</Button>
  <Button onClick={cancel("orders"); set(local.done, 7)}>Stop</Button>
</View>"#;
    let host = host();
    let mut rt = rt(host.clone());
    let t = ticket(&press(&rt, 2));
    rt.set_doc(edited(&rt, WITHOUT_OTHER));
    assert!(rt.waiting().is_empty(), "{:?}", rt.waiting());
    assert_eq!(*host.cancelled.borrow(), [t]);
    assert_eq!(req(&rt, "other", "pending"), Value::Bool(false));
}

/// Given a waiting `query orders`, when the button is pressed again before the answer, then
/// the host hears the first ticket through `Host::cancel` and only the second waits.
#[test]
fn the_host_hears_of_a_request_a_newer_one_replaced() {
    let host = host();
    let rt = rt(host.clone());
    let first = ticket(&press(&rt, 0));
    let second = ticket(&press(&rt, 0));
    assert_eq!(*host.cancelled.borrow(), [first]);
    let tickets: Vec<u64> = rt.waiting().into_iter().map(|w| w.0).collect();
    assert_eq!(tickets, [second]);
}
