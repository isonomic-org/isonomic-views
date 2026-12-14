// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Requests carry the reader's act that made them: one number per press or answer, the event
//! prop it came through, and none for what the view does by itself or after a late answer.

use std::{cell::RefCell, rc::Rc};

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{Act, Frame, Host, HostError, MemoryStore, Reply, Request, Runtime, Value};

/// A request's name and the act that made it.
type Seen = (String, Option<(u64, String)>);

/// Answers every call and query at once, or later when its name starts with `late`, and
/// records the act of each.
#[derive(Default)]
struct Recorder {
    seen: RefCell<Vec<Seen>>,
}

impl Recorder {
    fn take(&self, req: &Request<'_>) -> Result<Reply, HostError> {
        let act = req.act.map(|a| (a.serial, a.prop.to_string()));
        self.seen.borrow_mut().push((req.name.to_string(), act));
        Ok(match req.name.starts_with("late") {
            true => Reply::Later,
            false => Reply::Now(Value::Null),
        })
    }
}

impl Host for Recorder {
    fn call_begin(&self, req: &Request<'_>) -> Result<Reply, HostError> {
        self.take(req)
    }

    fn query_begin(&self, req: &Request<'_>) -> Result<Reply, HostError> {
        self.take(req)
    }

    fn confirm(&self, _: &str) -> Result<(), HostError> {
        Ok(())
    }
}

const SRC: &str = r#"<View version="0.1" onLoad={query("start", null, local.x)} local={{ x: null }}>
  <Button onClick={call("one"); call("two")}>Two</Button>
  <Button onClick={call("first"); confirm("Sure?"); call("after")}>Ask</Button>
  <Button onClick={call("late"); call("then")}>Late</Button>
  <Row onHover={query("hovered", null, local.x)}><Text>Hover</Text></Row>
</View>"#;

fn open() -> (Rc<Recorder>, Runtime) {
    let host = Rc::new(Recorder::default());
    let rt = Runtime::new(
        Doc::parse(SRC, &Limits::default()),
        host.clone(),
        MemoryStore::handle(),
        Limits::default(),
    );
    (host, rt)
}

fn node(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(nth)
        .unwrap()
}

fn press(rt: &Runtime, nth: usize) {
    rt.dispatch(
        node(rt, "Button", nth),
        "onClick",
        &Frame::root(),
        Value::Null,
    );
}

fn seen(host: &Recorder) -> Vec<Seen> {
    std::mem::take(&mut *host.seen.borrow_mut())
}

fn by(serial: u64) -> Option<(u64, String)> {
    Some((serial, "onClick".to_string()))
}

#[test]
fn one_press_is_one_act_and_the_next_press_another() {
    let (host, rt) = open();
    press(&rt, 0);
    let first = seen(&host);
    assert_eq!(first.len(), 2);
    assert_eq!(first[0].1, first[1].1);
    let serial = first[0].1.clone().expect("an act").0;
    assert_eq!(first[0].1, by(serial));
    press(&rt, 0);
    let again = seen(&host);
    assert_eq!(again[0].1, by(serial + 1));
}

#[test]
fn an_answer_to_a_question_is_an_act_of_its_own() {
    let (host, rt) = open();
    press(&rt, 1);
    let asked = seen(&host);
    assert_eq!(asked.len(), 1);
    let serial = asked[0].1.clone().expect("an act").0;
    rt.answer(true);
    let after = seen(&host);
    assert_eq!(after, [("after".to_string(), by(serial + 1))]);
}

#[test]
fn what_runs_after_a_late_answer_is_no_act() {
    let (host, rt) = open();
    let effects = rt.dispatch(
        node(&rt, "Button", 2),
        "onClick",
        &Frame::root(),
        Value::Null,
    );
    let ticket = effects
        .iter()
        .find_map(|e| match e {
            views_runtime::Effect::Waiting { ticket, .. } => Some(*ticket),
            _ => None,
        })
        .expect("the late call waits");
    let asked = seen(&host);
    assert_eq!(asked.len(), 1);
    assert!(asked[0].1.is_some());
    rt.settle(ticket, Ok(Value::Null));
    assert_eq!(seen(&host), [("then".to_string(), None)]);
}

#[test]
fn the_view_by_itself_and_a_hover_make_no_act() {
    let (host, rt) = open();
    rt.load();
    rt.hover(node(&rt, "Row", 0), &Frame::root(), true);
    let all = seen(&host);
    assert!(!all.is_empty());
    for (name, act) in all {
        assert_eq!(act, None, "{name}");
    }
}

#[test]
fn a_host_can_make_a_request_with_an_act_for_its_own_tests() {
    let args = Value::Null;
    let r = Request::new(3, "book", &args);
    assert_eq!(r.act, None);
    let r = r.by(Act::new(7, "onClick"));
    assert_eq!(r.act, Some(Act::new(7, "onClick")));
}
