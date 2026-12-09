// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! An answer at once that cannot be stored fails its request as a later one does; the
//! `request` scope follows the newest request of each name, of either kind; and a change to
//! one name computes again only the bindings that read it.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{Effect, FixtureHost, Frame, HostError, MemoryStore, Runtime, Value};

const SRC: &str = r#"<View local={{ rows: null, done: 0 }}>
  <Button onClick={query("orders", local.rows); set(local.done, 1)}>Load</Button>
  <Button onClick={query("save", local.rows); set(local.done, 2)}>Query save</Button>
  <Button onClick={call("save"); set(local.done, 3)}>Call save</Button>
  <Button onClick={query("other", local.rows)}>Other</Button>
  <Button onClick={call("quick")}>Quick</Button>
  <Text>{request.orders.pending ? "Loading" : "Idle"}</Text>
  <Text>{request["orders"].error ?? "fine"}</Text>
  <Text>{len(keys(request))}</Text>
  <Text>{request.quick.pending ?? "never"}</Text>
</View>"#;

const LOAD: usize = 0;
const QUERY_SAVE: usize = 1;
const CALL_SAVE: usize = 2;
const OTHER: usize = 3;
const QUICK: usize = 4;

fn rt(host: FixtureHost) -> Runtime {
    Runtime::new(
        Doc::parse(SRC, &Limits::default()),
        Rc::new(host),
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
        .expect("node")
}

fn press(rt: &Runtime, nth: usize) -> Vec<Effect> {
    let id = node(rt, "Button", nth);
    rt.dispatch(id, "onClick", &Frame::root(), Value::Null)
}

fn text(rt: &Runtime, nth: usize) -> String {
    rt.text(node(rt, "Text", nth), &Frame::root())
}

fn req(rt: &Runtime, name: &str, field: &str) -> Value {
    rt.get(&["request".into(), name.into(), field.into()])
}

fn ticket(effects: &[Effect]) -> u64 {
    effects
        .iter()
        .find_map(|e| match e {
            Effect::Waiting { ticket, .. } => Some(*ticket),
            _ => None,
        })
        .expect("a waiting request")
}

fn too_long() -> Value {
    Value::list(vec![Value::Num(1.0); Limits::default().max_list + 1])
}

fn later() -> FixtureHost {
    ["orders", "save", "other"]
        .into_iter()
        .fold(FixtureHost::default(), |h, n| h.with_later(n))
        .with_result("quick", Value::Null)
}

/// The failed request in `effects`, its message, and the codes on the node that ran it.
fn failure(rt: &Runtime, effects: &[Effect]) -> (String, Vec<String>) {
    let [
        Effect::Host {
            request,
            ok: false,
            message: Some(m),
        },
    ] = effects
    else {
        panic!("not one failed request: {effects:?}");
    };
    assert_eq!(request, "query orders");
    let codes = rt.diagnostics().into_iter().map(|d| d.code).collect();
    (m.clone(), codes)
}

#[test]
fn an_answer_at_once_that_cannot_be_stored_fails_as_a_later_one_does() {
    let now = rt(FixtureHost::default().with_result("orders", too_long()));
    let at_once = press(&now, LOAD);
    let later_rt = rt(later());
    let t = ticket(&press(&later_rt, LOAD));
    let settled = later_rt.settle(t, Ok(too_long()));
    for (rt, effects) in [(&now, at_once), (&later_rt, settled)] {
        let (message, codes) = failure(rt, &effects);
        assert!(message.contains("at most"), "{message}");
        assert_eq!(codes, ["limit-state"]);
        assert_eq!(req(rt, "orders", "error").to_text(), message);
        assert_eq!(req(rt, "orders", "pending"), Value::Bool(false));
        assert_eq!(text(rt, 1), message);
        // Nothing is stored and the rest of the list does not run.
        assert_eq!(rt.state("local.rows"), Value::Null);
        assert_eq!(rt.state("local.done"), Value::Num(0.0));
    }
}

#[test]
fn an_answer_at_once_that_is_stored_runs_the_rest() {
    let rows = Value::list(vec![Value::Num(1.0)]);
    let rt = rt(FixtureHost::default().with_result("orders", rows.clone()));
    let effects = press(&rt, LOAD);
    assert!(
        matches!(effects.first(), Some(Effect::Host { ok: true, .. })),
        "{effects:?}"
    );
    assert_eq!(rt.state("local.rows"), rows);
    assert_eq!(rt.state("local.done"), Value::Num(1.0));
    assert_eq!(req(&rt, "orders", "error"), Value::Null);
}

#[test]
fn the_scope_follows_the_newest_request_of_a_name_of_either_kind() {
    let rt = rt(later());
    let q = ticket(&press(&rt, QUERY_SAVE));
    let c = ticket(&press(&rt, CALL_SAVE));
    // The older query ends, by an answer or a failure: the newer call still waits.
    rt.settle(q, Err(HostError::Failed("down".into())));
    assert_eq!(req(&rt, "save", "pending"), Value::Bool(true));
    assert_eq!(req(&rt, "save", "error"), Value::Null);
    rt.settle(c, Ok(Value::Null));
    assert_eq!(req(&rt, "save", "pending"), Value::Bool(false));
    assert_eq!(rt.state("local.done"), Value::Num(3.0));
}

#[test]
fn an_older_answer_after_the_newer_one_changes_nothing() {
    let rt = rt(later());
    let q = ticket(&press(&rt, QUERY_SAVE));
    let c = ticket(&press(&rt, CALL_SAVE));
    rt.settle(c, Err(HostError::Failed("no".into())));
    let error = req(&rt, "save", "error");
    assert!(error.to_text().contains("no"), "{error:?}");
    rt.settle(q, Ok(Value::list(vec![])));
    assert_eq!(req(&rt, "save", "error"), error);
    assert_eq!(req(&rt, "save", "pending"), Value::Bool(false));
}

#[test]
fn cancel_ends_every_request_of_the_name() {
    let src = r#"<View local={{ rows: null }}>
  <Button onClick={query("save", local.rows)}>Q</Button>
  <Button onClick={call("save")}>C</Button>
  <Button onClick={cancel("save")}>Stop</Button>
</View>"#;
    let rt = Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(later()),
        MemoryStore::handle(),
        Limits::default(),
    );
    press(&rt, 0);
    press(&rt, 1);
    press(&rt, 2);
    assert_eq!(req(&rt, "save", "pending"), Value::Bool(false));
    assert!(rt.waiting().is_empty());
}

#[test]
fn a_binding_on_one_name_is_not_computed_again_for_another_name() {
    let rt = rt(later());
    let read = |rt: &Runtime| (text(rt, 0), text(rt, 1));
    read(&rt);
    let before = rt.evals();
    let t = ticket(&press(&rt, OTHER));
    read(&rt);
    rt.settle(t, Ok(Value::Null));
    read(&rt);
    assert_eq!(rt.evals(), before);
    // Its own name, by a member or by an index, is computed again.
    let t = ticket(&press(&rt, LOAD));
    assert_eq!(read(&rt), ("Loading".into(), "fine".into()));
    assert_eq!(rt.evals(), before + 2);
    rt.settle(t, Err(HostError::Failed("down".into())));
    assert_eq!(read(&rt).0, "Idle");
    assert_eq!(rt.evals(), before + 4);
}

#[test]
fn a_binding_on_the_whole_scope_follows_every_name() {
    let rt = rt(later());
    assert_eq!(text(&rt, 2), "0");
    press(&rt, OTHER);
    assert_eq!(text(&rt, 2), "1");
    press(&rt, QUICK);
    assert_eq!(text(&rt, 2), "2");
}

#[test]
fn a_request_that_reads_as_before_computes_nothing_again() {
    let rt = rt(later());
    assert_eq!(text(&rt, 3), "never");
    press(&rt, QUICK);
    assert_eq!(text(&rt, 3), "false");
    let before = rt.evals();
    press(&rt, QUICK);
    assert_eq!(text(&rt, 3), "false");
    assert_eq!(rt.evals(), before);
}
