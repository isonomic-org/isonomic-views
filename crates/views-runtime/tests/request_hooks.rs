// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `onSuccess` and `onError` after a `call` or `query`, answered at once or later, and the
//! node that waits for its request being busy.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{Effect, FixtureHost, Frame, HostError, MemoryStore, Runtime, Value};

const SRC: &str = r#"<View local={{ log: [], n: 0 }}>
  <Button onClick={call("save"); append(local.log, "after")} onSuccess={append(local.log, "ok")} onError={append(local.log, "error: " + event)}>Save</Button>
  <Button onClick={call("nope"); append(local.log, "after")} onSuccess={append(local.log, "ok")} onError={append(local.log, "error: " + event)}>Fail</Button>
  <Button onClick={call("slow")} onSuccess={append(local.log, "ok"); call("nope")} onError={append(local.log, "error")}>Slow</Button>
  <Button onClick={set(local.n, 1)} onHover={call("slow")} onSuccess={append(local.log, "ok")}>Plain</Button>
  <Form onSubmit={call("save", event)} onSuccess={append(local.log, "sent")}><Button type="submit">Send</Button></Form>
</View>"#;

fn rt() -> Runtime {
    let host = FixtureHost::default()
        .with_result("save", Value::Null)
        .with_result("slow", Value::Null)
        .with_later("slow");
    Runtime::new(
        Doc::parse(SRC, &Limits::default()),
        Rc::new(host),
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn node(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    (rt.doc().preorder().into_iter())
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(nth)
        .unwrap()
}

fn press(rt: &Runtime, nth: usize) -> Vec<Effect> {
    let b = node(rt, "Button", nth);
    rt.dispatch(b, "onClick", &Frame::root(), Value::Null)
}

fn log(rt: &Runtime) -> Vec<String> {
    let v = rt.get(&["local".into(), "log".into()]);
    (v.as_list().unwrap_or(&[]).iter())
        .map(Value::to_text)
        .collect()
}

#[test]
fn on_success_runs_after_the_rest_of_the_list() {
    let rt = rt();
    press(&rt, 0);
    assert_eq!(log(&rt), ["after", "ok"]);
}

#[test]
fn on_error_runs_with_the_message_and_the_rest_is_dropped() {
    let rt = rt();
    press(&rt, 1);
    let log = log(&rt);
    assert_eq!(log.len(), 1, "{log:?}");
    assert!(
        log[0].starts_with("error: ") && log[0].contains("nope"),
        "{log:?}"
    );
}

#[test]
fn a_later_answer_runs_the_hook_and_the_node_is_busy_until_then() {
    let rt = rt();
    let b = node(&rt, "Button", 2);
    let eff = press(&rt, 2);
    let Some(Effect::Waiting { ticket, .. }) = eff.first() else {
        panic!("{eff:?}");
    };
    assert!(rt.busy(b, &Frame::root()));
    assert!(log(&rt).is_empty());
    rt.settle(*ticket, Ok(Value::Null));
    assert!(!rt.busy(b, &Frame::root()));
    // The hook's own failed call runs no hook.
    assert_eq!(log(&rt), ["ok"]);
    // A failed later answer runs onError.
    let eff = press(&rt, 2);
    let Some(Effect::Waiting { ticket, .. }) = eff.first() else {
        panic!("{eff:?}");
    };
    rt.settle(*ticket, Err(HostError::Denied("offline".into())));
    assert_eq!(log(&rt), ["ok", "error"]);
}

#[test]
fn a_list_without_a_request_runs_no_hook() {
    let rt = rt();
    press(&rt, 3);
    assert!(log(&rt).is_empty());
}

#[test]
fn a_hover_request_runs_no_hook_and_leaves_the_button_free() {
    let rt = rt();
    let b = node(&rt, "Button", 3);
    let eff = rt.dispatch(b, "onHover", &Frame::root(), Value::Bool(true));
    let Some(Effect::Waiting { ticket, .. }) = eff.first() else {
        panic!("{eff:?}");
    };
    assert!(!rt.busy(b, &Frame::root()));
    rt.settle(*ticket, Ok(Value::Null));
    assert!(log(&rt).is_empty());
}

#[test]
fn a_form_runs_on_success_after_its_submit_call() {
    let rt = rt();
    let form = node(&rt, "Form", 0);
    rt.submit(form, &Frame::root());
    assert_eq!(log(&rt), ["sent"]);
}
