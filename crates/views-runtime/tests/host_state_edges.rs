// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the host is asked before a question or a dialog, a request that fails at once, a
//! denied data name across edits, and shared changes picked up next to a viewer's own write.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{Effect, FixtureHost, Frame, Host, HostError, MemoryStore, Runtime, Value};

fn rt(src: &str, host: Rc<dyn Host>) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn nodes(rt: &Runtime, tag: &str) -> Vec<NodeId> {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .collect()
}

fn press(rt: &Runtime, i: usize) -> Vec<Effect> {
    rt.dispatch(
        nodes(rt, "Button")[i],
        "onClick",
        &Frame::root(),
        Value::Null,
    )
}

fn local(rt: &Runtime, field: &str) -> Value {
    rt.get(&["local".into(), field.into()])
}

/// Grants dialogs only while `grant` is set; counts the data names it is asked for.
#[derive(Default)]
struct Gate {
    grant: Cell<bool>,
    asked: RefCell<Vec<String>>,
}

impl Host for Gate {
    fn dialog(&self, _title: &str) -> Result<(), HostError> {
        if self.grant.get() {
            Ok(())
        } else {
            Err(HostError::Denied("a dialog".into()))
        }
    }

    fn data(&self, name: &str) -> Result<Value, HostError> {
        self.asked.borrow_mut().push(name.to_string());
        Err(HostError::Denied(format!("data '{name}'")))
    }
}

#[test]
fn a_question_with_only_a_title_is_shown_to_the_host_by_its_title() {
    let host = Rc::new(FixtureHost::default());
    let rt = rt(
        r#"<View><Button onClick={confirm({title: "Delete all rows?", ok: "Delete"})}>Go</Button></View>"#,
        host.clone(),
    );
    let effects = press(&rt, 0);
    assert!(matches!(&effects[..], [Effect::Confirm(_)]), "{effects:?}");
    assert_eq!(host.said.borrow().as_slice(), ["Delete all rows?"]);
}

#[test]
fn a_later_grant_clears_the_refusal_warning() {
    let host = Rc::new(Gate::default());
    let rt = rt(
        r#"<View local={{ open: true }}><Dialog bind={local.open} title="Add"><Text>x</Text></Dialog></View>"#,
        host.clone(),
    );
    let d = nodes(&rt, "Dialog")[0];
    assert!(!rt.open_dialog(d, &Frame::root()));
    assert_eq!(local(&rt, "open"), Value::Bool(false));
    assert_eq!(rt.diagnostics().len(), 1);
    host.grant.set(true);
    rt.set(&["local".into(), "open".into()], Value::Bool(true))
        .expect("set");
    assert!(rt.open_dialog(d, &Frame::root()));
    assert_eq!(local(&rt, "open"), Value::Bool(true));
    assert!(rt.diagnostics().is_empty(), "{:?}", rt.diagnostics());
}

#[test]
fn a_malformed_request_stops_the_list_like_a_failed_one() {
    let host = Rc::new(FixtureHost::default());
    let rt = rt(
        r#"<View local={{ done: 0 }}><Button onClick={query("rows", 1, 2, 3, 4, 5); set(local.done, 1)}>Go</Button></View>"#,
        host,
    );
    let effects = press(&rt, 0);
    assert!(
        matches!(effects.first(), Some(Effect::Error(_))),
        "{effects:?}"
    );
    assert_eq!(local(&rt, "done"), Value::Num(0.0));
    assert!(!rt.diagnostics().is_empty());
}

const DATA: &str =
    r#"<View><Text>{data.secret == null ? "none" : "some"}</Text><Text>{1 + 1}</Text></View>"#;

#[test]
fn a_denied_data_name_is_asked_once_and_its_diagnostic_lasts_through_edits() {
    let host = Rc::new(Gate::default());
    let mut rt = rt(DATA, host.clone());
    let text = nodes(&rt, "Text")[0];
    assert_eq!(rt.text(text, &Frame::root()), "none");
    let denied = |rt: &Runtime| {
        rt.diagnostics()
            .iter()
            .filter(|d| d.code == "host-denied")
            .count()
    };
    assert_eq!(denied(&rt), 1);
    rt.set_doc(Doc::parse(
        &DATA.replace("1 + 1", "1 + 2"),
        &Limits::default(),
    ));
    assert_eq!(rt.text(text, &Frame::root()), "none");
    assert_eq!(denied(&rt), 1, "the denial is still reported after an edit");
    assert_eq!(host.asked.borrow().as_slice(), ["secret"]);
    assert!(
        rt.set(&["data".into(), "secret".into()], Value::Num(1.0))
            .is_err()
    );
}

#[test]
fn an_own_write_does_not_hide_a_change_made_by_another_viewer() {
    let store = MemoryStore::handle();
    let src = r#"<View shared={{ price: 25, seats: 49 }}><Text>{shared.price}</Text><Text>{shared.seats}</Text></View>"#;
    let viewer = || {
        Runtime::new(
            Doc::parse(src, &Limits::default()),
            Rc::new(FixtureHost::default()),
            store.clone(),
            Limits::default(),
        )
    };
    let (a, b) = (viewer(), viewer());
    let texts = |rt: &Runtime| {
        nodes(rt, "Text")
            .into_iter()
            .map(|id| rt.text(id, &Frame::root()))
            .collect::<Vec<_>>()
    };
    assert_eq!(texts(&b), ["25", "49"]);
    a.set(&["shared".into(), "price".into()], Value::Num(99.0))
        .expect("set");
    b.set(&["shared".into(), "seats".into()], Value::Num(26.0))
        .expect("set");
    assert_eq!(texts(&b), ["99", "26"], "b must not keep the old price");
    assert!(!b.sync());
}
