// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The time of a frame (`today()`, `now()`) and the `Timer` component, with the fixture
//! host's clock moved by hand.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{
    DenyAll, Effect, FixtureHost, Frame, Host, MAX_TIMERS, MemoryStore, Runtime, Value,
};

/// 2026-11-14 23:30:00 UTC.
const T0: f64 = 1_794_699_000.0;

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

fn texts(rt: &Runtime) -> Vec<String> {
    nodes(rt, "Text")
        .into_iter()
        .map(|id| rt.text(id, &Frame::root()))
        .collect()
}

fn local(rt: &Runtime, field: &str) -> Value {
    rt.get(&["local".into(), field.into()])
}

/// One frame as the renderer makes it: tick, then name every timer in the document.
fn frame(rt: &Runtime) -> Vec<Effect> {
    let effects = rt.tick();
    for id in nodes(rt, "Timer") {
        rt.timer(id, &Frame::root());
    }
    effects
}

const CLOCK: &str = r#"<View>
  <Text>{formatDate(today(), "yyyy-MM-dd")}</Text>
  <Text>{formatTime(now(), "HH:mm:ss")}</Text>
  <Text>{duration(now() - 1794699000)}</Text>
  <Text>{today() == null ? "no clock" : "clock"}</Text>
</View>"#;

#[test]
fn without_a_clock_the_time_is_null() {
    let rt = rt(CLOCK, Rc::new(DenyAll));
    assert!(rt.tick().is_empty());
    assert_eq!(texts(&rt)[3], "no clock");
    assert_eq!(texts(&rt)[0], "\u{2014}");
}

#[test]
fn every_formula_in_a_frame_sees_the_time_of_its_tick() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 60));
    let rt = rt(CLOCK, host.clone());
    rt.tick();
    // The reader is an hour east of UTC, so it is already the next day there.
    assert_eq!(
        texts(&rt),
        ["2026-11-15", "00:30:00", "0:00", "clock"].map(String::from)
    );
    host.advance(75.0);
    // The host's clock moved; the frame's did not.
    assert_eq!(texts(&rt)[1], "00:30:00");
    rt.tick();
    assert_eq!(texts(&rt)[1..3], ["00:31:15", "1:15"].map(String::from));
}

const TIMERS: &str = r#"<View local={{ n: 0, last: 0, on: true, once: 0, fast: 0, out: null }}>
  <Timer every={2} running={local.on} onTick={set(local.n, local.n + 1); set(local.last, event)} />
  <Timer every={5} repeat={false} onTick={set(local.once, local.once + 1)} />
  <Timer every={0.001} onTick={set(local.fast, local.fast + 1)} />
  <Timer every={3} onTick={call("save", null, local.out)} />
  <Timer every={now() > 0 ? 0 : -1} onTick={set(local.n, 100)} />
</View>"#;

#[test]
fn a_timer_fires_when_its_period_has_passed_and_once_when_it_is_late() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt(TIMERS, host.clone());
    assert!(frame(&rt).is_empty());
    // The one whose period is not a positive number never starts.
    assert_eq!(rt.timers(), 4);
    assert!(rt.next_tick().is_some_and(|d| (d - 0.1).abs() < 1e-3));
    host.advance(1.5);
    frame(&rt);
    assert_eq!(local(&rt, "n"), Value::Num(0.0));
    host.advance(0.75);
    frame(&rt);
    assert_eq!(
        (local(&rt, "n"), local(&rt, "last")),
        (Value::Num(1.0), Value::Num(1.0))
    );
    // Ten periods later it fires once, and counts from then.
    host.advance(20.0);
    frame(&rt);
    assert_eq!(
        (local(&rt, "n"), local(&rt, "last")),
        (Value::Num(2.0), Value::Num(2.0))
    );
    host.advance(1.0);
    frame(&rt);
    assert_eq!(local(&rt, "n"), Value::Num(2.0));
    // The shortest period is a tenth of a second, however small `every` is.
    assert_eq!(local(&rt, "fast"), Value::Num(4.0));
    assert_eq!(local(&rt, "once"), Value::Num(1.0));
}

#[test]
fn a_timer_that_is_off_or_not_shown_stops_and_starts_afresh() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt(TIMERS, host.clone());
    frame(&rt);
    host.advance(1.5);
    rt.set(&["local".into(), "on".into()], Value::Bool(false))
        .expect("set");
    frame(&rt);
    assert_eq!(rt.timers(), 3);
    host.advance(5.0);
    frame(&rt);
    assert_eq!(local(&rt, "n"), Value::Num(0.0));
    rt.set(&["local".into(), "on".into()], Value::Bool(true))
        .expect("set");
    frame(&rt);
    host.advance(1.5);
    frame(&rt);
    assert_eq!(local(&rt, "n"), Value::Num(0.0));
    host.advance(0.75);
    frame(&rt);
    assert_eq!(local(&rt, "n"), Value::Num(1.0));
    // A frame that does not name the timers (they are in a hidden branch) stops them all.
    rt.tick();
    rt.tick();
    assert_eq!((rt.timers(), rt.next_tick()), (0, None));
}

#[test]
fn a_timer_may_not_call_the_host_by_itself() {
    let host = Rc::new(
        FixtureHost::default()
            .with_time(T0, 0)
            .with_result("save", Value::str("saved")),
    );
    let rt = rt(TIMERS, host.clone());
    frame(&rt);
    host.advance(3.0);
    let effects = frame(&rt);
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Host { ok: false, request, .. } if request == "call")),
        "{effects:?}"
    );
    assert_eq!(local(&rt, "out"), Value::Null);
}

#[test]
fn only_so_many_timers_run() {
    let src = r#"<View local={{ n: 0 }}><For each={range(0, 40)} as="i"><Timer every={1} onTick={set(local.n, local.n + 1)} /></For></View>"#;
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt(src, host.clone());
    let show = |rt: &Runtime| {
        let effects = rt.tick();
        let each = nodes(rt, "For")[0];
        let timer = nodes(rt, "Timer")[0];
        for f in rt.for_frames(each, &Frame::root()) {
            rt.timer(timer, &f);
        }
        effects
    };
    show(&rt);
    assert_eq!(rt.timers(), MAX_TIMERS);
    assert!(rt.diagnostics().iter().any(|d| d.code == "limit"));
    host.advance(1.0);
    assert_eq!(show(&rt).len(), MAX_TIMERS);
    assert_eq!(local(&rt, "n"), Value::Num(MAX_TIMERS as f64));
}
