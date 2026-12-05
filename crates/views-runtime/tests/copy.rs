// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `copy(text)` action: through the host, which denies it by default.

use std::rc::Rc;

use views_expr::Value;
use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Effect, FixtureHost, Frame, Host, MemoryStore, Runtime};

const SRC: &str = r#"<View version="0.1" local={{ code: "INV-0042", n: 0 }}>
  <Button onClick={copy(local.code); set(local.n, local.n + 1)}>Copy</Button>
  <Button onClick={copy(""); set(local.n, 10)}>Empty</Button>
</View>"#;

fn runtime(host: Rc<dyn Host>) -> Runtime {
    Runtime::new(
        Doc::parse(SRC, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn button(rt: &Runtime, nth: usize) -> NodeId {
    let doc = rt.doc();
    doc.preorder()
        .into_iter()
        .filter(|id| doc.nodes[id].tag == "Button")
        .nth(nth)
        .expect("button")
}

fn n(rt: &Runtime) -> Value {
    rt.get(&["local".into(), "n".into()])
}

#[test]
fn copy_hands_the_text_to_the_renderer_when_the_host_allows() {
    let host = Rc::new(FixtureHost::default());
    let rt = runtime(host.clone());
    let eff = rt.dispatch(button(&rt, 0), "onClick", &Frame::root(), Value::Null);
    assert!(
        eff.iter()
            .any(|e| matches!(e, Effect::Copy(t) if t == "INV-0042"))
    );
    assert_eq!(*host.copied.borrow(), ["INV-0042"]);
    assert_eq!(n(&rt), Value::Num(1.0));
}

#[test]
fn a_denied_copy_is_reported_and_the_list_goes_on() {
    let rt = runtime(Rc::new(DenyAll));
    let eff = rt.dispatch(button(&rt, 0), "onClick", &Frame::root(), Value::Null);
    assert!(!eff.iter().any(|e| matches!(e, Effect::Copy(_))));
    assert!(
        eff.iter()
            .any(|e| matches!(e, Effect::Host { ok: false, request, .. } if request == "copy"))
    );
    assert!(rt.diagnostics().iter().any(|d| d.code == "action"));
    assert_eq!(n(&rt), Value::Num(1.0));
}

#[test]
fn copying_nothing_is_an_error() {
    let host = Rc::new(FixtureHost::default());
    let rt = runtime(host.clone());
    let eff = rt.dispatch(button(&rt, 1), "onClick", &Frame::root(), Value::Null);
    assert!(matches!(&eff[0], Effect::Error(m) if m.contains("nothing to copy")));
    assert!(host.copied.borrow().is_empty());
}
