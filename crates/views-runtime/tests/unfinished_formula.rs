// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A formula that stops early: held back while its node is still being written, reported
//! once the node is complete, since no more input can finish it.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime};

fn runtime(src: &str) -> Runtime {
    let limits = Limits::default();
    Runtime::new(
        Doc::parse(src, &limits),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        limits,
    )
}

fn first(rt: &Runtime, tag: &str) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .find(|id| rt.doc().nodes[id].tag == tag)
        .expect("a node with the tag")
}

fn codes(rt: &Runtime) -> Vec<String> {
    rt.diagnostics().into_iter().map(|d| d.code).collect()
}

/// Given a finished view whose `{local.n +}` is closed as markup but unfinished as a formula,
/// when its text is read, then the reader sees a blank and the writer gets `expr-syntax`.
#[test]
fn an_unfinished_formula_in_a_finished_view_is_reported() {
    let rt = runtime("<View local={{ n: 1 }}><Text>{local.n +}</Text></View>");
    let t = first(&rt, "Text");
    assert_eq!(rt.text(t, &Frame::root()), "");
    assert_eq!(codes(&rt), ["expr-syntax"], "{:?}", rt.diagnostics());
}

/// Given an element still being written whose prop holds `{local.n +}`, when the prop is
/// read, then it is null and nothing is reported; once the element is closed, the same prop
/// is reported as `expr-syntax`.
#[test]
fn an_unfinished_prop_waits_for_its_element_then_is_reported() {
    let streaming = runtime("<View local={{ n: 1 }}><Text title={local.n +}>a");
    let t = first(&streaming, "Text");
    assert!(!streaming.doc().nodes[&t].complete);
    assert_eq!(
        streaming.eval(t, "title", &Frame::root()),
        views_expr::Value::Null
    );
    assert!(
        codes(&streaming).is_empty(),
        "{:?}",
        streaming.diagnostics()
    );

    let mut rt = streaming;
    let limits = Limits::default();
    rt.set_doc(Doc::parse(
        "<View local={{ n: 1 }}><Text title={local.n +}>a</Text></View>",
        &limits,
    ));
    let t = first(&rt, "Text");
    assert!(rt.doc().nodes[&t].complete);
    assert_eq!(rt.eval(t, "title", &Frame::root()), views_expr::Value::Null);
    assert_eq!(codes(&rt), ["expr-syntax"], "{:?}", rt.diagnostics());
}

/// Given a formula that is not merely unfinished (`{local.n 1}`), when read on an element
/// still being written, then it is reported at once: no more input can repair it.
#[test]
fn a_formula_that_is_wrong_is_reported_while_streaming() {
    let rt = runtime("<View local={{ n: 1 }}><Text title={local.n 1}>a");
    let t = first(&rt, "Text");
    assert_eq!(rt.eval(t, "title", &Frame::root()), views_expr::Value::Null);
    assert_eq!(codes(&rt), ["expr-syntax"], "{:?}", rt.diagnostics());
}
