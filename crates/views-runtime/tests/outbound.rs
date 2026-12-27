// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `copy`, `download`, `print` and `ask`: only from a press, through the host, which denies
//! by default.

use std::rc::Rc;

use views_expr::Value;
use views_ir::{Doc, Limits, NodeId};
use views_runtime::{
    DenyAll, Effect, FixtureHost, Host, HostError, MAX_COPY_CHARS, MemoryStore, Message, Runtime,
    file_name,
};

fn rt(src: &str, host: Rc<dyn Host>) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn node(rt: &Runtime, tag: &str) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .find(|id| rt.doc().nodes[id].tag == tag)
        .unwrap()
}

fn press(rt: &Runtime) -> Vec<Effect> {
    let b = node(rt, "Button");
    rt.dispatch(b, "onClick", &views_runtime::Frame::root(), Value::Null)
}

fn button(actions: &str) -> String {
    format!("<View><Button label=\"Go\" onClick={{{actions}}} /></View>")
}

fn refused(e: &Effect) -> bool {
    matches!(e, Effect::Host { ok: false, .. })
}

#[test]
fn a_press_copies_through_the_host() {
    let host = Rc::new(FixtureHost::default());
    let rt = rt(&button("copy(\"hello\")"), host.clone());
    assert_eq!(
        press(&rt),
        vec![Effect::Copy {
            text: "hello".into()
        }]
    );
    assert_eq!(*host.handed.borrow(), vec!["copy hello".to_string()]);
}

#[test]
fn the_default_host_refuses_every_one() {
    for a in [
        "copy(\"x\")",
        "download(\"a.txt\", \"x\")",
        "print()",
        "ask(\"Show more\")",
    ] {
        let rt = rt(&button(a), Rc::new(DenyAll));
        let out = press(&rt);
        assert_eq!(out.len(), 1, "{a}");
        assert!(refused(&out[0]), "{a}: {out:?}");
        assert!(
            rt.diagnostics().iter().any(|d| d.code == "action"),
            "{a}: a refusal leaves a warning"
        );
    }
}

#[test]
fn nothing_is_handed_out_on_load() {
    let host = Rc::new(FixtureHost::default());
    let src = "<View onLoad={copy(\"x\"); download(\"a\", \"b\"); print(); ask(\"hi\")}><Text>x</Text></View>";
    let rt = rt(src, host.clone());
    let out = rt.load();
    assert_eq!(out.len(), 4, "{out:?}");
    assert!(out.iter().all(refused), "{out:?}");
    assert!(host.handed.borrow().is_empty());
}

#[test]
fn a_hover_is_not_a_press() {
    let host = Rc::new(FixtureHost::default());
    let src = "<View><Button label=\"Go\" onHover={copy(\"x\")} /></View>";
    let rt = rt(src, host.clone());
    let b = node(&rt, "Button");
    let out = rt.dispatch(
        b,
        views_runtime::ON_HOVER,
        &views_runtime::Frame::root(),
        Value::Bool(true),
    );
    assert!(out.iter().all(refused), "{out:?}");
    assert!(host.handed.borrow().is_empty());
}

#[test]
fn copy_refuses_an_empty_or_huge_text() {
    let host = Rc::new(FixtureHost::default());
    let rt = rt(&button("copy(\"\")"), host.clone());
    assert!(matches!(press(&rt)[0], Effect::Error(_)));
    let src = "<View><Button label=\"Go\" onClick={copy(local.big)} /></View>";
    let rt = Runtime::new(
        Doc::parse(src, &Limits::default()),
        host.clone(),
        MemoryStore::handle(),
        Limits::default(),
    );
    rt.set(
        &["local".into(), "big".into()],
        Value::str("x".repeat(MAX_COPY_CHARS + 1)),
    )
    .ok();
    let out = press(&rt);
    // The state limit may refuse so long a text first; either way nothing is copied.
    assert!(!matches!(out.first(), Some(Effect::Copy { .. })), "{out:?}");
    assert!(host.handed.borrow().is_empty());
}

#[test]
fn download_cleans_the_name() {
    let host = Rc::new(FixtureHost::default());
    let rt = rt(
        &button("download(\"../../etc/report: final?.csv\", \"a,b\")"),
        host.clone(),
    );
    let out = press(&rt);
    assert!(matches!(&out[0], Effect::Host { ok: true, .. }), "{out:?}");
    assert_eq!(
        *host.handed.borrow(),
        vec!["download report final.csv".to_string()]
    );
    assert_eq!(file_name("C:\\Users\\a\\x.txt"), "x.txt");
    assert_eq!(file_name("..."), "download.txt");
    assert_eq!(file_name(" .hidden "), "hidden");
    assert_eq!(file_name(&"n".repeat(300)).chars().count(), 120);
}

#[test]
fn print_and_ask_reach_the_host() {
    let host = Rc::new(FixtureHost::default());
    let rt = rt(
        &button("print(); ask(\"  Show the next week  \")"),
        host.clone(),
    );
    let out = press(&rt);
    assert!(
        out.iter()
            .all(|e| matches!(e, Effect::Host { ok: true, .. })),
        "{out:?}"
    );
    assert_eq!(
        *host.handed.borrow(),
        vec!["print".to_string(), "ask Show the next week".to_string()]
    );
}

#[derive(Default)]
struct Keeps(std::cell::RefCell<Vec<(String, Value)>>);

impl Host for Keeps {
    fn message(&self, msg: &Message<'_>) -> Result<(), HostError> {
        assert!(msg.act.is_some(), "a message carries its press");
        self.0
            .borrow_mut()
            .push((msg.text.into(), msg.context.cloned().unwrap_or_default()));
        Ok(())
    }
}

#[test]
fn ask_attaches_only_the_context_it_names() {
    let host = Rc::new(Keeps::default());
    let src =
        "<View><Button label=\"Go\" onClick={ask(\"Compare these\", {ids: [1, 2]})} /></View>";
    let rt = rt(src, host.clone());
    press(&rt);
    let sent = host.0.borrow();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, "Compare these");
    assert_eq!(
        sent[0].1.field("ids"),
        Value::list(vec![Value::Num(1.0), Value::Num(2.0)])
    );
}

#[test]
fn an_empty_message_is_not_sent() {
    let host = Rc::new(Keeps::default());
    let rt = rt(&button("ask(\"   \")"), host.clone());
    assert!(matches!(press(&rt)[0], Effect::Error(_)));
    assert!(host.0.borrow().is_empty());
}
