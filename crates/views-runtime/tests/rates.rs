// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rate caps per view over host time, and the runtime limits a host tunes in `Limits`.

use std::rc::Rc;

use views_ir::{Doc, LimitKind, Limits, NodeId};
use views_runtime::{Effect, FixtureHost, Frame, Host, MemoryStore, Runtime, Value};

/// 2026-11-14 23:30:00 UTC.
const T0: f64 = 1_794_699_000.0;

fn rt_with(src: &str, host: Rc<dyn Host>, limits: Limits) -> Runtime {
    Runtime::new(
        Doc::parse(src, &limits),
        host,
        MemoryStore::handle(),
        limits,
    )
}

fn rt(src: &str, host: Rc<dyn Host>) -> Runtime {
    rt_with(src, host, Limits::default())
}

fn nodes(rt: &Runtime, tag: &str) -> Vec<NodeId> {
    let doc = rt.doc();
    (doc.preorder().into_iter())
        .filter(|id| doc.nodes[id].tag == tag)
        .collect()
}

fn click(rt: &Runtime) -> Vec<Effect> {
    rt.dispatch(
        nodes(rt, "Button")[0],
        "onClick",
        &Frame::root(),
        Value::Null,
    )
}

fn frame(rt: &Runtime) -> Vec<Effect> {
    let effects = rt.tick();
    for id in nodes(rt, "Timer") {
        rt.timer(id, &Frame::root());
    }
    effects
}

fn run_for(rt: &Runtime, host: &FixtureHost, seconds: f64, step: f64) -> Vec<Effect> {
    let mut out = frame(rt);
    let mut t = 0.0;
    while t < seconds {
        host.advance(step);
        t += step;
        out.extend(frame(rt));
    }
    out
}

fn notices(effects: &[Effect]) -> usize {
    (effects.iter())
        .filter(|e| matches!(e, Effect::Notify { .. }))
        .count()
}

fn rate_warnings(rt: &Runtime) -> Vec<views_ir::Diagnostic> {
    (rt.diagnostics().into_iter())
        .filter(|d| d.code == "limit-rate")
        .collect()
}

#[test]
fn notices_from_a_timer_are_capped_over_time() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt(
        r#"<View><Timer every={0.1} onTick={notify("tick " + event)} /></View>"#,
        host.clone(),
    );
    let shown = notices(&run_for(&rt, &host, 9.5, 0.1));
    assert_eq!(shown, 6);
    let warned = rate_warnings(&rt);
    assert_eq!(warned.len(), 1, "one warning for the place, not one a skip");
    assert_eq!(warned[0].limit, Some(LimitKind::Rate));
    assert!(
        warned[0]
            .message
            .contains("more than 6 notifications in 10 s"),
        "{}",
        warned[0].message
    );
}

#[test]
fn host_requests_from_a_timer_are_capped_over_time() {
    let host = Rc::new(
        FixtureHost::default()
            .with_time(T0, 0)
            .with_result("q", Value::list(vec![Value::Num(1.0)])),
    );
    let rt = rt(
        r#"<View local={{ out: null }}><Timer every={0.1} onTick={query("q", local.out)} /></View>"#,
        host.clone(),
    );
    let started = run_for(&rt, &host, 9.5, 0.1)
        .into_iter()
        .filter(|e| matches!(e, Effect::Host { .. } | Effect::Waiting { .. }))
        .count();
    assert_eq!(started, 20);
    assert_eq!(rate_warnings(&rt).len(), 1);
}

#[test]
fn notices_from_many_presses_are_capped_over_time() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt(
        r#"<View><Button onClick={notify("a"); notify("b")}>x</Button></View>"#,
        host.clone(),
    );
    let mut shown = 0;
    for _ in 0..30 {
        rt.tick();
        shown += notices(&click(&rt));
        host.advance(0.03);
    }
    assert_eq!(shown, 6);
}

#[test]
fn the_window_lets_one_more_through_exactly_one_window_later() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt(
        r#"<View><Button onClick={notify("n")}>x</Button></View>"#,
        host.clone(),
    );
    rt.tick();
    let first: usize = (0..8).map(|_| notices(&click(&rt))).sum();
    assert_eq!(first, 6);
    host.advance(9.5);
    rt.tick();
    assert_eq!(notices(&click(&rt)), 0);
    host.advance(0.5);
    rt.tick();
    assert_eq!(notices(&click(&rt)), 1, "the first six left the window");
}

#[test]
fn no_ten_second_window_holds_more_than_the_cap() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt(
        r#"<View><Button onClick={notify("n")}>x</Button></View>"#,
        host.clone(),
    );
    let (mut at, mut x, mut now) = (vec![], 0x5eed_0011_u64, 0.0);
    while now < 60.0 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let dt = (x % 1_000) as f64 / 1_000.0;
        host.advance(dt);
        now += dt;
        rt.tick();
        if notices(&click(&rt)) > 0 {
            at.push(now);
        }
    }
    assert!(at.len() > 6);
    for (i, t) in at.iter().enumerate() {
        let in_window = at[i..].iter().take_while(|u| **u < t + 10.0 - 1e-9).count();
        assert!(
            in_window <= 6,
            "{in_window} notices in the 10 s from {t:.2}"
        );
    }
}

#[test]
fn time_that_goes_back_clears_the_window() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt(
        r#"<View><Button onClick={notify("n")}>x</Button></View>"#,
        host.clone(),
    );
    rt.tick();
    let first: usize = (0..6).map(|_| notices(&click(&rt))).sum();
    assert_eq!(first, 6);
    host.advance(-3600.0);
    rt.tick();
    assert_eq!(notices(&click(&rt)), 1);
}

#[test]
fn questions_are_capped_over_time() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt(
        r#"<View><Button onClick={confirm("Sure?")}>x</Button></View>"#,
        host.clone(),
    );
    let mut asked = 0;
    for _ in 0..10 {
        rt.tick();
        if click(&rt).iter().any(|e| matches!(e, Effect::Confirm(_))) {
            asked += 1;
            rt.answer(false);
        }
        host.advance(0.5);
    }
    assert_eq!(asked, 3);
}

#[test]
fn without_host_time_only_the_list_cap_holds() {
    let rt = rt(
        r#"<View><Button onClick={notify("a"); notify("b"); notify("c"); notify("d")}>x</Button></View>"#,
        Rc::new(FixtureHost::default()),
    );
    let shown: usize = (0..5).map(|_| notices(&click(&rt))).sum();
    assert_eq!(shown, 15);
}

#[test]
fn tuned_caps_from_a_stored_form_are_obeyed() {
    let mut j = serde_json::to_value(Limits::default()).unwrap_or_default();
    j["max_timers"] = serde_json::json!(2);
    j["max_notices"] = serde_json::json!(1);
    j["max_notice_chars"] = serde_json::json!(5);
    j["max_notices_per_window"] = serde_json::json!(100);
    let limits: Limits = serde_json::from_value(j).unwrap_or_default();
    assert_eq!(limits.max_timers, 2);
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt_with(
        r#"<View><Timer every={1} /><Timer every={1} /><Timer every={1} /><Timer every={1} /><Button onClick={notify("a long text"); notify("b")}>x</Button></View>"#,
        host,
        limits,
    );
    frame(&rt);
    assert_eq!(rt.timers(), 2);
    let timers: Vec<_> = (rt.diagnostics().into_iter())
        .filter(|d| d.code == "limit")
        .collect();
    assert_eq!(timers.len(), 2);
    assert!(timers.iter().all(|d| d.limit == Some(LimitKind::Timers)));
    let said: Vec<String> = (click(&rt).into_iter())
        .filter_map(|e| match e {
            Effect::Notify { text, .. } => Some(text),
            _ => None,
        })
        .collect();
    assert_eq!(said, vec!["a lo…".to_string()]);
}

#[test]
fn a_formula_out_of_steps_says_which_limit() {
    let rt = rt_with(
        r#"<View><Text>{sum(map(range(400), i => sum(map(range(400), j => j))))}</Text><Text>{1 / 0}</Text></View>"#,
        Rc::new(FixtureHost::default()),
        Limits::default().with_max_expr_steps(1_000),
    );
    for id in nodes(&rt, "Text") {
        rt.text(id, &Frame::root());
    }
    let evals: Vec<_> = (rt.diagnostics().into_iter())
        .filter(|d| d.code == "expr-eval")
        .collect();
    assert!(
        evals.iter().any(|d| d.limit == Some(LimitKind::Steps)),
        "{evals:?}"
    );
}
