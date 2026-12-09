// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Timer` props written as text, a pause written between frames, finished one-shot timers
//! under the limit, and the clock that no loop variable can stand in for. The fixture host's
//! clock is moved by hand.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{Effect, FixtureHost, Frame, MAX_TIMERS, MemoryStore, Runtime, Value};

/// 2026-11-14 23:30:00 UTC.
const T0: f64 = 1_794_699_000.0;

fn rt(src: &str, host: Rc<FixtureHost>) -> Runtime {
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

fn local(rt: &Runtime, field: &str) -> Value {
    rt.get(&["local".into(), field.into()])
}

/// One frame as the renderer makes it: tick, then name every timer in the document.
fn frame(rt: &Runtime) {
    rt.tick();
    for id in nodes(rt, "Timer") {
        rt.timer(id, &Frame::root());
    }
}

fn clocked() -> Rc<FixtureHost> {
    Rc::new(FixtureHost::default().with_time(T0, 0))
}

#[test]
fn every_written_as_text_is_the_period() {
    let host = clocked();
    let rt = rt(
        r#"<View local={{ n: 0 }}><Timer every="2" onTick={set(local.n, local.n + 1)} /></View>"#,
        host.clone(),
    );
    frame(&rt);
    assert_eq!(rt.timers(), 1);
    for _ in 0..3 {
        host.advance(2.0);
        frame(&rt);
    }
    assert_eq!(local(&rt, "n"), Value::Num(3.0));
}

#[test]
fn repeat_written_as_text_false_runs_once() {
    let host = clocked();
    let rt = rt(
        r#"<View local={{ n: 0, last: 0 }}><Timer every={1} repeat="false" onTick={set(local.n, local.n + 1); set(local.last, event)} /></View>"#,
        host.clone(),
    );
    frame(&rt);
    for _ in 0..5 {
        host.advance(1.0);
        frame(&rt);
    }
    assert_eq!(local(&rt, "n"), Value::Num(1.0));
    assert_eq!(local(&rt, "last"), Value::Num(1.0), "the run counts from 1");
    assert_eq!(rt.next_tick(), None);
}

#[test]
fn running_written_as_text_false_pauses() {
    let host = clocked();
    let rt = rt(
        r#"<View local={{ n: 0 }}><Timer every={1} running="false" onTick={set(local.n, 1)} /></View>"#,
        host.clone(),
    );
    frame(&rt);
    host.advance(5.0);
    frame(&rt);
    assert_eq!((rt.timers(), local(&rt, "n")), (0, Value::Num(0.0)));
}

#[test]
fn a_pause_written_before_the_due_frame_holds_in_it() {
    let host = clocked();
    let rt = rt(
        r#"<View local={{ n: 0, on: true }}><Timer every={1} running={local.on} onTick={set(local.n, local.n + 1)} /></View>"#,
        host.clone(),
    );
    frame(&rt);
    host.advance(0.5);
    frame(&rt);
    rt.set(&["local".into(), "on".into()], Value::Bool(false))
        .expect("set");
    host.advance(0.5);
    frame(&rt);
    assert_eq!(local(&rt, "n"), Value::Num(0.0), "the pause holds at 1 s");
    // A resume waits a whole period from the frame it is seen in.
    rt.set(&["local".into(), "on".into()], Value::Bool(true))
        .expect("set");
    frame(&rt);
    host.advance(0.9);
    frame(&rt);
    assert_eq!(local(&rt, "n"), Value::Num(0.0));
    host.advance(0.1);
    frame(&rt);
    assert_eq!(local(&rt, "n"), Value::Num(1.0));
}

#[test]
fn finished_single_run_timers_hold_no_place_under_the_limit() {
    let host = clocked();
    let once = r#"<Timer every={1} repeat={false} onTick={set(local.once, local.once + 1)} />"#
        .repeat(MAX_TIMERS);
    let src = format!(
        r#"<View local={{{{ once: 0, live: 0 }}}}>{once}<Timer every={{local.once == {MAX_TIMERS} ? 1 : 0}} onTick={{set(local.live, local.live + 1)}} /></View>"#
    );
    let rt = rt(&src, host.clone());
    frame(&rt);
    host.advance(1.0);
    frame(&rt);
    assert_eq!(local(&rt, "once"), Value::Num(MAX_TIMERS as f64));
    host.advance(1.0);
    frame(&rt);
    assert_eq!(
        local(&rt, "live"),
        Value::Num(1.0),
        "{:?}",
        rt.diagnostics()
    );
    assert!(rt.diagnostics().iter().all(|d| d.code != "limit"));
}

#[test]
fn more_than_the_limit_leaves_one_limit_diagnostic_per_extra_timer() {
    let host = clocked();
    let timers = r#"<Timer every={1} onTick={set(local.n, local.n + 1)} />"#.repeat(MAX_TIMERS + 2);
    let rt = rt(
        &format!(r#"<View local={{{{ n: 0 }}}}>{timers}</View>"#),
        host.clone(),
    );
    frame(&rt);
    assert_eq!(rt.timers(), MAX_TIMERS);
    let limits = rt
        .diagnostics()
        .into_iter()
        .filter(|d| d.code == "limit")
        .count();
    assert_eq!(limits, 2);
}

#[test]
fn a_loop_variable_cannot_stand_in_for_the_clock() {
    let host = clocked();
    let rt = rt(
        r#"<View><For each={[{now: 0}]} as="$clock"><Text>{formatDate(today(), "yyyy-MM-dd")}</Text></For></View>"#,
        host,
    );
    rt.tick();
    let each = nodes(&rt, "For")[0];
    let text = nodes(&rt, "Text")[0];
    let frames = rt.for_frames(each, &Frame::root());
    assert_eq!(rt.text(text, &frames[0]), "2026-11-14");
}

#[test]
fn an_action_cannot_write_the_clock() {
    let rt = rt(
        r#"<View><Button onClick={set($clock.now, 0)}>Go</Button><Text>{formatDate(today(), "yyyy-MM-dd")}</Text></View>"#,
        clocked(),
    );
    rt.tick();
    let button = nodes(&rt, "Button")[0];
    let effects = rt.dispatch(button, "onClick", &Frame::root(), Value::Null);
    assert!(
        effects.iter().any(|e| matches!(e, Effect::Error(_))),
        "{effects:?}"
    );
    assert_eq!(rt.text(nodes(&rt, "Text")[0], &Frame::root()), "2026-11-14");
}

#[test]
fn a_timer_that_later_gets_a_place_loses_its_limit_warning() {
    let host = clocked();
    let once = r#"<Timer every={1} repeat={false} onTick={set(local.once, local.once + 1)} />"#
        .repeat(MAX_TIMERS);
    let src = format!(
        r#"<View local={{{{ once: 0, live: 0 }}}}>{once}<Timer every={{1}} onTick={{set(local.live, local.live + 1)}} /></View>"#
    );
    let rt = rt(&src, host.clone());
    frame(&rt);
    let limit = |rt: &Runtime| {
        rt.diagnostics()
            .iter()
            .filter(|d| d.code == "limit")
            .count()
    };
    assert_eq!(limit(&rt), 1, "the 17th waits for a place");
    for _ in 0..3 {
        host.advance(1.0);
        frame(&rt);
    }
    assert!(local(&rt, "live").as_num().is_some_and(|n| n >= 1.0));
    assert_eq!(limit(&rt), 0, "{:?}", rt.diagnostics());
}
