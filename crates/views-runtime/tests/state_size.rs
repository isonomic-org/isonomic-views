// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! How big stored state may grow: every list and record in a write, and each scope whole.

use std::{collections::BTreeMap, rc::Rc};

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Effect, FixtureHost, Frame, Host, MemoryStore, Runtime, Value};

fn rt_with(src: &str, host: Rc<dyn Host>, limits: Limits) -> Runtime {
    Runtime::new(
        Doc::parse(src, &limits),
        host,
        MemoryStore::handle(),
        limits,
    )
}

fn rt(src: &str) -> Runtime {
    rt_with(src, Rc::new(DenyAll), Limits::default())
}

fn find(rt: &Runtime, tag: &str) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .find(|id| rt.doc().nodes[id].tag == tag)
        .expect("node")
}

fn press(rt: &Runtime) -> Vec<Effect> {
    rt.dispatch(find(rt, "Button"), "onClick", &Frame::root(), Value::Null)
}

fn codes(rt: &Runtime) -> Vec<String> {
    rt.diagnostics().into_iter().map(|d| d.code).collect()
}

/// Values in `v`, counting lists and records, but stopping past `most` so that a value that
/// repeats itself cannot make the count slow.
fn count(v: &Value, most: usize) -> usize {
    fn go(v: &Value, n: &mut usize, most: usize) {
        if *n > most {
            return;
        }
        *n += 1;
        match v {
            Value::List(l) => l.iter().for_each(|x| go(x, n, most)),
            Value::Map(m) => m.values().for_each(|x| go(x, n, most)),
            _ => {}
        }
    }
    let mut n = 0;
    go(v, &mut n, most);
    n
}

#[test]
fn a_value_that_holds_itself_twice_stops_at_the_limit() {
    for scope in ["local", "shared"] {
        let src = format!(
            "<View {scope}={{{{ a: [1] }}}}><Button onClick={{set({scope}.a, [{scope}.a, {scope}.a])}}>x</Button></View>"
        );
        let rt = rt(&src);
        let cap = rt.limits().max_state_values;
        let mut refused = 0;
        for _ in 0..40 {
            let before = rt.state(scope);
            let eff = press(&rt);
            if let [Effect::Error(m)] = eff.as_slice() {
                assert!(m.contains("at most 50000 values"), "{m}");
                assert_eq!(rt.state(scope), before, "a refused write stores nothing");
                refused += 1;
            }
        }
        assert!(refused > 20, "{scope}: {refused}");
        assert!(count(&rt.state(scope), cap) <= cap, "{scope}");
        assert_eq!(codes(&rt), ["limit-state"], "{scope}");
    }
}

#[test]
fn a_timer_that_appends_cannot_grow_state_without_bound() {
    let src = r#"<View local={{ log: [], seq: [] }}>
  <Timer every={1} onTick={append(local.log, local.log); append(local.seq, 1)} />
</View>"#;
    let host = Rc::new(FixtureHost::default().with_time(1_794_699_000.0, 0));
    let limits = Limits {
        max_state_values: 2_000,
        ..Limits::default()
    };
    let rt = rt_with(src, host.clone(), limits);
    for _ in 0..1200 {
        rt.tick();
        rt.timer(find(&rt, "Timer"), &Frame::root());
        host.advance(1.0);
    }
    let local = rt.local();
    assert!(count(&local, 2_000) <= 2_000);
    // The log stopped at the values limit, the other list at the list limit, and each tick
    // still tries both.
    assert!(local.field("log").as_list().is_some_and(|l| l.len() < 20));
    assert_eq!(local.field("seq").as_list().map(<[Value]>::len), Some(500));
    assert_eq!(codes(&rt), ["limit-state"]);
}

#[test]
fn every_list_in_a_write_is_bounded_not_only_the_outermost() {
    let rt = rt("<View local={{ a: null }}></View>");
    let long = Value::list(vec![Value::Num(1.0); 501]);
    let err = rt
        .set_state("local.a", Value::list(vec![long.clone()]))
        .unwrap_err();
    assert!(err.contains("at most 500 items"), "{err}");
    let deep = Value::map(BTreeMap::from([("rows".to_string(), long)]));
    assert!(rt.set_state("local.a", deep).is_err());
    assert_eq!(rt.state("local.a"), Value::Null);
}

#[test]
fn a_record_has_a_width_limit() {
    let rt = rt(
        "<View local={{ r: {} }}><Button onClick={set(local.r.extra, 1); set(local.r.k0, 2)}>x</Button></View>",
    );
    for i in 0..500 {
        rt.set_state(&format!("local.r.k{i}"), Value::Num(0.0))
            .unwrap();
    }
    let eff = press(&rt);
    assert!(
        matches!(&eff[0], Effect::Error(m) if m.contains("at most 500 fields")),
        "{eff:?}"
    );
    // A field the record already has may still change.
    assert!(matches!(eff[1], Effect::Set { .. }), "{eff:?}");
    assert_eq!(rt.state("local.r.extra"), Value::Null);
    assert_eq!(rt.state("local.r.k0"), Value::Num(2.0));
    assert_eq!(codes(&rt), ["limit-state"]);
    let wide: BTreeMap<String, Value> = (0..501).map(|i| (format!("f{i}"), Value::Null)).collect();
    assert!(rt.set_state("local.w", Value::map(wide)).is_err());
}

#[test]
fn text_in_a_scope_is_bounded_with_its_field_names() {
    let limits = Limits {
        max_state_text: 100,
        ..Limits::default()
    };
    let rt = rt_with("<View></View>", Rc::new(DenyAll), limits);
    rt.set_state("shared.a", Value::str("x".repeat(60)))
        .unwrap();
    assert!(
        rt.set_state("shared.b", Value::str("y".repeat(60)))
            .is_err()
    );
    // Replacing a text with a shorter one frees its room.
    rt.set_state("shared.a", Value::str("x")).unwrap();
    rt.set_state("shared.b", Value::str("y".repeat(60)))
        .unwrap();
    assert_eq!(rt.state("shared.b").to_text().len(), 60);
}

#[test]
fn limits_saved_before_the_state_limits_still_load() {
    let old = r#"{"max_nodes":2000,"max_depth":32,"max_source":262144,"max_text":16384,
        "max_list":500,"max_expr_steps":100000,"max_render_us":50000}"#;
    let l: Limits = serde_json::from_str(old).unwrap();
    assert_eq!(l, Limits::default());
    let d = Limits::default();
    assert_eq!(
        (d.max_state_values, d.max_state_text, d.max_record_fields),
        (50_000, 1024 * 1024, 500)
    );
}
