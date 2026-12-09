// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A form that waits for the request its submit started stops waiting however that request
//! ends without its answer: `cancel(name)`, the host timeout, a newer request of the same
//! name, or the form leaving the view. Then the next submit runs `onSubmit` again.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{FixtureHost, Frame, MemoryStore, Runtime, Value};

const SRC: &str = r#"<View local={{ s: "x", sent: 0 }}>
  <Form onSubmit={set(local.sent, local.sent + 1); call("save", event)}>
    <TextField bind={local.s} />
  </Form>
  <Button onClick={cancel("save")}>Stop</Button>
  <Button onClick={call("save", {s: "other"})}>Again</Button>
</View>"#;

fn host() -> Rc<FixtureHost> {
    Rc::new(
        FixtureHost::default()
            .with_later("save")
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

fn first(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(nth)
        .expect(tag)
}

fn sent(rt: &Runtime) -> Value {
    rt.get(&["local".into(), "sent".into()])
}

/// Submit the form and check it now waits: a second submit does nothing.
fn submit_and_wait(rt: &Runtime) -> NodeId {
    let form = first(rt, "Form", 0);
    rt.submit(form, &Frame::root());
    assert!(rt.form_pending(form, &Frame::root()));
    assert!(rt.submit(form, &Frame::root()).is_empty());
    assert_eq!(sent(rt), Value::Num(1.0));
    form
}

/// The form no longer waits, and the next submit runs `onSubmit`.
fn submits_again(rt: &Runtime, form: NodeId) {
    assert!(!rt.form_pending(form, &Frame::root()));
    rt.submit(form, &Frame::root());
    assert_eq!(sent(rt), Value::Num(2.0));
}

fn press(rt: &Runtime, nth: usize) {
    rt.dispatch(
        first(rt, "Button", nth),
        "onClick",
        &Frame::root(),
        Value::Null,
    );
}

#[test]
fn a_cancel_ends_the_wait() {
    let rt = rt(host());
    let form = submit_and_wait(&rt);
    press(&rt, 0);
    submits_again(&rt, form);
}

#[test]
fn the_host_timeout_ends_the_wait() {
    let host = host();
    let rt = rt(host.clone());
    rt.set_request_timeout(Some(5.0));
    rt.tick();
    let form = submit_and_wait(&rt);
    host.advance(4.0);
    rt.tick();
    assert!(rt.form_pending(form, &Frame::root()), "inside the timeout");
    host.advance(2.0);
    rt.tick();
    submits_again(&rt, form);
}

#[test]
fn a_newer_request_of_the_same_name_ends_the_wait() {
    let rt = rt(host());
    let form = submit_and_wait(&rt);
    press(&rt, 1);
    assert_eq!(rt.waiting().len(), 1, "the newer one waits");
    submits_again(&rt, form);
}

#[test]
fn the_form_leaving_the_view_ends_the_wait() {
    let mut rt = rt(host());
    let form = submit_and_wait(&rt);
    let without = SRC.replace(
        "<Form onSubmit={set(local.sent, local.sent + 1); call(\"save\", event)}>\n    <TextField bind={local.s} />\n  </Form>\n",
        "",
    );
    assert_ne!(without, SRC);
    let next = rt.doc().reparse(&without, &Limits::default()).0;
    rt.set_doc(next);
    assert!(rt.waiting().is_empty());
    assert!(!rt.form_pending(form, &Frame::root()));
    // Brought back, the form takes a submit at once.
    let next = rt.doc().reparse(SRC, &Limits::default()).0;
    rt.set_doc(next);
    let back = first(&rt, "Form", 0);
    assert!(!rt.form_pending(back, &Frame::root()));
    rt.submit(back, &Frame::root());
    assert_eq!(sent(&rt), Value::Num(2.0));
}
