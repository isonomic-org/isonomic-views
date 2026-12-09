// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a host app does from outside a view: change its data, and read and write state.

use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{Frame, Host, HostError, MemoryStore, Runtime, Value};

/// A host whose data the app changes while the view is open.
#[derive(Default)]
struct LiveHost {
    data: RefCell<BTreeMap<String, Value>>,
    asked: RefCell<Vec<String>>,
}

impl LiveHost {
    fn put(&self, name: &str, v: Value) {
        self.data.borrow_mut().insert(name.into(), v);
    }
}

impl Host for LiveHost {
    fn data(&self, name: &str) -> Result<Value, HostError> {
        self.asked.borrow_mut().push(name.into());
        self.data
            .borrow()
            .get(name)
            .cloned()
            .ok_or_else(|| HostError::Denied(format!("data '{name}'")))
    }
}

const VIEW: &str = r#"<View local={{ open: false }} shared={{ seats: 3 }}>
  <Text>{data.sales.total}</Text>
  <Text>{data.team.size}</Text>
  <Text>{shared.seats} {local.open}</Text>
</View>"#;

fn setup() -> (Rc<LiveHost>, Runtime) {
    let host = Rc::new(LiveHost::default());
    host.put(
        "sales",
        Value::from_json(&serde_json::json!({ "total": 10 })),
    );
    host.put("team", Value::from_json(&serde_json::json!({ "size": 4 })));
    let rt = Runtime::new(
        Doc::parse(VIEW, &Limits::default()),
        host.clone(),
        MemoryStore::handle(),
        Limits::default(),
    );
    (host, rt)
}

fn text(rt: &Runtime, nth: usize) -> String {
    let id: NodeId = rt
        .doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == "Text")
        .nth(nth)
        .unwrap();
    rt.text(id, &Frame::root())
}

#[test]
fn data_is_asked_once_until_the_host_says_it_changed() {
    let (host, rt) = setup();
    assert_eq!(text(&rt, 0), "10");
    host.put(
        "sales",
        Value::from_json(&serde_json::json!({ "total": 12 })),
    );
    assert_eq!(text(&rt, 0), "10", "a cached value stays until reloaded");
    let before = host.asked.borrow().len();
    rt.reload_data(Some("sales"));
    assert_eq!(text(&rt, 0), "12");
    assert_eq!(text(&rt, 1), "4");
    let asked: Vec<String> = host.asked.borrow()[before..].to_vec();
    assert_eq!(
        asked,
        vec!["sales".to_string()],
        "only the named source is asked again"
    );
}

#[test]
fn reloading_every_source_asks_for_each_one_the_view_reads() {
    let (host, rt) = setup();
    assert_eq!(text(&rt, 1), "4");
    host.put(
        "sales",
        Value::from_json(&serde_json::json!({ "total": 1 })),
    );
    host.put("team", Value::from_json(&serde_json::json!({ "size": 9 })));
    host.put("unread", Value::Num(1.0));
    let before = host.asked.borrow().len();
    rt.reload_data(None);
    assert_eq!((text(&rt, 0), text(&rt, 1)), ("1".into(), "9".into()));
    let mut asked: Vec<String> = host.asked.borrow()[before..].to_vec();
    asked.sort();
    assert_eq!(asked, vec!["sales".to_string(), "team".to_string()]);
}

#[test]
fn a_source_withdrawn_is_null_and_reported_and_its_return_clears_the_report() {
    let (host, rt) = setup();
    host.data.borrow_mut().remove("team");
    rt.reload_data(Some("team"));
    assert_eq!(text(&rt, 1), "");
    assert!(
        rt.diagnostics()
            .iter()
            .any(|d| d.code == "host-denied" && d.message.contains("team"))
    );
    host.put("team", Value::from_json(&serde_json::json!({ "size": 5 })));
    rt.reload_data(Some("team"));
    assert_eq!(text(&rt, 1), "5");
    assert!(rt.diagnostics().iter().all(|d| d.code != "host-denied"));
}

#[test]
fn reloading_data_keeps_local_and_shared_state() {
    let (_host, rt) = setup();
    rt.set_state("local.open", Value::Bool(true)).unwrap();
    rt.set_state("shared.seats", Value::Num(7.0)).unwrap();
    rt.reload_data(None);
    assert_eq!(text(&rt, 2), "7 true");
}

#[test]
fn state_reads_and_writes_by_dotted_path() {
    let (_host, rt) = setup();
    assert_eq!(rt.state("shared.seats"), Value::Num(3.0));
    assert_eq!(rt.state("data.team.size"), Value::Num(4.0));
    assert_eq!(rt.state("nowhere.at.all"), Value::Null);
    rt.set_state("shared.seats", Value::Num(8.0)).unwrap();
    assert_eq!(text(&rt, 2), "8 false");
    for bad in [
        "data.sales",
        "request.x",
        "local",
        "",
        "local..x",
        "shared.",
    ] {
        assert!(
            rt.set_state(bad, Value::Num(1.0)).is_err(),
            "{bad} is refused"
        );
    }
    assert_eq!(rt.state("data.sales.total"), Value::Num(10.0));
}
