// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The conversation host: a declared action goes to the conversation from a press of the
//! reader, once per press, with the declared values; nothing else does.

use std::{cell::RefCell, rc::Rc};

use serde_json::json;
use views_artifacts::{
    ArtifactStore, CREATE, Conversation, ConversationHost, MAX_ACTION_TEXT, MemoryStore,
    SentAction, UPDATE, ViewTools,
};
use views_catalog::Tier;
use views_ir::{Doc, Limits, NodeId};
use views_runtime::{Effect, FixtureHost, Frame, Host, HostError, Runtime, Value};

/// Keeps what it is sent; refuses while `closed`.
#[derive(Default)]
struct Log {
    sent: RefCell<Vec<SentAction>>,
    closed: std::cell::Cell<bool>,
}

impl Conversation for Log {
    fn send(&self, action: &SentAction) -> Result<(), HostError> {
        if self.closed.get() {
            return Err(HostError::Failed("the conversation has ended".into()));
        }
        self.sent.borrow_mut().push(action.clone());
        Ok(())
    }
}

const SRC: &str = r#"<View version="0.1" local={{ on: false, x: null, long: "" }} actions={[
  {name: "book", label: "Book this flight", values: {flight: "text", seats: "number", window: "boolean"}},
  {name: "more", label: "Show me more"}
]}>
  <Button onClick={call("book", {flight: "AB1", seats: 2, window: true})}>Book</Button>
  <Button onClick={call("book", {flight: "AB1"}); call("more")}>Twice</Button>
  <Button onClick={call("book", {colour: "red"})}>Undeclared value</Button>
  <Button onClick={call("book", {seats: "two"})}>Wrong kind</Button>
  <Button onClick={call("book", {flight: local.long})}>Long</Button>
  <Button onClick={call("save")}>Function</Button>
  <Button onClick={confirm("Sure?"); call("more")}>Ask first</Button>
  <Button onClick={query("late", null, local.x); call("more")}>After a late answer</Button>
  <Button onClick={call("book", null)}>No values</Button>
  <Switch label="On" bind={local.on} onChange={call("more")} />
  <Row onHover={confirm("Hover?"); call("more")}><Text>Hover</Text></Row>
</View>"#;

struct Fixture {
    log: Rc<Log>,
    host: Rc<ConversationHost<Rc<Log>, FixtureHost>>,
    rt: Runtime,
    store: MemoryStore,
}

fn open_with(src: &str) -> Fixture {
    let mut store = MemoryStore::default();
    let made = ViewTools::default().call(
        &mut store,
        CREATE,
        &json!({ "title": "Flights", "source": src }),
    );
    assert!(made.ok, "{:?}", made.diagnostics);
    let stored = store.latest("view_1").expect("stored");
    let log = Rc::new(Log::default());
    let inner = FixtureHost::default()
        .with_result("save", Value::Bool(true))
        .with_later("late");
    let host = Rc::new(ConversationHost::new(log.clone(), &stored).with_host(inner));
    let rt = Runtime::new(
        Doc::parse(&stored.source, &Limits::default()),
        host.clone(),
        views_runtime::MemoryStore::handle(),
        Limits::default(),
    );
    Fixture {
        log,
        host,
        rt,
        store,
    }
}

fn open() -> Fixture {
    open_with(SRC)
}

fn node(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(nth)
        .unwrap()
}

fn press(f: &Fixture, nth: usize) -> Vec<Effect> {
    f.rt.dispatch(
        node(&f.rt, "Button", nth),
        "onClick",
        &Frame::root(),
        Value::Null,
    )
}

/// Each host request of the effects: its label, whether it was granted, and why not.
fn requests(effects: &[Effect]) -> Vec<(String, bool, String)> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::Host {
                request,
                ok,
                message,
            } => Some((request.clone(), *ok, message.clone().unwrap_or_default())),
            _ => None,
        })
        .collect()
}

fn sent(f: &Fixture) -> Vec<SentAction> {
    std::mem::take(&mut *f.log.sent.borrow_mut())
}

#[test]
fn a_press_sends_the_declared_action_with_its_values() {
    let f = open();
    let r = requests(&press(&f, 0));
    assert_eq!(r, [("call book".to_string(), true, String::new())]);
    let s = sent(&f);
    assert_eq!(s.len(), 1);
    let a = &s[0];
    assert_eq!((a.view.as_str(), a.version), ("view_1", 1));
    assert_eq!(a.action, "book");
    assert_eq!(a.text, "Book this flight");
    assert_eq!(
        a.values,
        json!({ "flight": "AB1", "seats": 2.0, "window": true })
    );
    assert!(a.act > 0);
    assert_eq!(
        a.to_json(),
        json!({ "view": "view_1", "version": 1, "action": "book",
                "values": { "flight": "AB1", "seats": 2.0, "window": true } })
    );
    // The next press is a new act, and sends again.
    press(&f, 0);
    let again = sent(&f);
    assert_eq!(again.len(), 1);
    assert!(again[0].act > a.act);
    // A null record sends no values.
    press(&f, 8);
    assert_eq!(sent(&f)[0].values, json!({}));
}

#[test]
fn one_press_sends_one_action() {
    let f = open();
    let r = requests(&press(&f, 1));
    assert_eq!(r.len(), 2, "{r:?}");
    assert!(r[0].1);
    assert!(!r[1].1);
    assert!(r[1].2.contains("one press sends one action"), "{r:?}");
    assert_eq!(sent(&f).len(), 1);
}

#[test]
fn values_must_be_the_declared_ones_of_their_kinds() {
    let f = open();
    for (nth, words) in [(2, "declares no value 'colour'"), (3, "must be number")] {
        let r = requests(&press(&f, nth));
        assert_eq!(r.len(), 1);
        assert!(!r[0].1);
        assert!(r[0].2.contains(words), "{r:?}");
    }
    assert!(sent(&f).is_empty());
    let long = "a".repeat(MAX_ACTION_TEXT + 1);
    f.rt.set(&["local".into(), "long".into()], Value::str(&long))
        .ok();
    let r = requests(&press(&f, 4));
    assert!(r.iter().all(|r| !r.1), "{r:?}");
    assert!(sent(&f).is_empty());
}

#[test]
fn what_is_not_declared_goes_to_the_host_it_wraps() {
    let f = open();
    let r = requests(&press(&f, 5));
    assert_eq!(r, [("call save".to_string(), true, String::new())]);
    assert!(sent(&f).is_empty());
    assert!(f.host.data("anything").is_err());
    assert!(f.host.call("save", &Value::Null).is_ok());
    // Without the act a declared action has no way out.
    assert!(f.host.call("book", &Value::Null).is_err());
}

#[test]
fn the_answer_to_a_question_is_a_press_of_its_own() {
    let f = open();
    press(&f, 6);
    assert!(sent(&f).is_empty());
    f.rt.answer(true);
    let s = sent(&f);
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].action, "more");
}

#[test]
fn nothing_is_sent_after_a_late_answer_on_a_change_or_on_a_hover() {
    let f = open();
    let effects = press(&f, 7);
    let ticket = effects
        .iter()
        .find_map(|e| match e {
            Effect::Waiting { ticket, .. } => Some(*ticket),
            _ => None,
        })
        .expect("the query waits");
    let r = requests(&f.rt.settle(ticket, Ok(Value::Null)));
    assert!(r.iter().any(|r| r.0 == "call more" && !r.1), "{r:?}");
    let sw = node(&f.rt, "Switch", 0);
    let r = requests(
        &f.rt
            .dispatch(sw, "onChange", &Frame::root(), Value::Bool(true)),
    );
    assert!(r.iter().all(|r| !r.1), "{r:?}");
    let row = node(&f.rt, "Row", 0);
    f.rt.hover(row, &Frame::root(), true);
    f.rt.answer(true);
    assert!(sent(&f).is_empty());
}

#[test]
fn a_refusal_of_the_conversation_is_the_view_s_error_and_the_next_press_tries_again() {
    let f = open();
    f.log.closed.set(true);
    let r = requests(&press(&f, 0));
    assert!(!r[0].1);
    assert!(r[0].2.contains("the conversation has ended"), "{r:?}");
    f.log.closed.set(false);
    assert!(requests(&press(&f, 0))[0].1);
    assert_eq!(sent(&f).len(), 1);
}

#[test]
fn a_newer_version_brings_its_own_actions() {
    let mut f = open();
    let tools = ViewTools::default();
    let r = tools.call(
        &mut f.store,
        UPDATE,
        &json!({ "id": "view_1", "edits": [
            { "find": "{name: \"book\", label: \"Book this flight\"", "replace": "{name: \"hold\", label: \"Hold this flight\"" },
            { "find": "call(\"book\", {flight: \"AB1\", seats: 2, window: true})", "replace": "call(\"hold\", {flight: \"AB1\"})" },
        ] }),
    );
    assert!(r.ok, "{r:?}");
    let v2 = f.store.latest("view_1").unwrap();
    f.host.show(&v2);
    let names: Vec<String> = f.host.actions().into_iter().map(|a| a.name).collect();
    assert_eq!(names, ["hold", "more"]);
    f.rt.set_doc(Doc::parse(&v2.source, &Limits::default()));
    press(&f, 0);
    let s = sent(&f);
    assert_eq!((s[0].action.as_str(), s[0].version), ("hold", 2));
    // "book" is no longer declared: it is a function of the host now, which has none.
    let r = requests(&press(&f, 1));
    assert!(!r[0].1, "{r:?}");
}

#[test]
fn the_host_says_the_conversation_tier_and_keeps_popups_inside() {
    let f = open();
    assert_eq!(f.host.tier(), Tier::Conversation);
    assert!(f.host.contain_overlays());
}

#[test]
fn the_tools_check_views_in_the_conversation_tier() {
    let src = r#"<View version="0.1"><StepTrail steps={["One"]} /></View>"#;
    let mut store = MemoryStore::default();
    let input = json!({ "title": "Steps", "source": src });
    let tools = ViewTools::default();
    assert_eq!(tools.tier(), Tier::Conversation);
    assert!(tools.call(&mut store, CREATE, &input).ok);
    let base = ViewTools::default().with_tier(Tier::Base);
    let r = base.call(&mut store, CREATE, &input);
    assert!(!r.ok);
    assert!(r.diagnostics.iter().any(|d| d.code == "outside-tier"));
    let gate =
        json!({ "title": "Pay", "source": r#"<View version="0.1"><ApprovalCard /></View>"# });
    let r = tools.call(&mut store, CREATE, &gate);
    assert!(r.diagnostics.iter().any(|d| d.code == "gate-component"));
}

#[test]
fn a_view_without_actions_sends_nothing() {
    let f = open_with(r#"<View version="0.1"><Button onClick={call("book")}>Book</Button></View>"#);
    assert!(f.host.actions().is_empty());
    let r = requests(&press(&f, 0));
    assert!(!r[0].1);
    assert!(sent(&f).is_empty());
}
