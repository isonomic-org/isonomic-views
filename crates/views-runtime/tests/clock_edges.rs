// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The frame's time at its edges: the reader's midnight, the widest offsets, a clock set
//! back, and a clock that the host gives only after the first frame or takes away.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{Effect, FixtureHost, Frame, MemoryStore, Runtime, Time, Value};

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

fn texts(rt: &Runtime) -> Vec<String> {
    nodes(rt, "Text")
        .into_iter()
        .map(|id| rt.text(id, &Frame::root()))
        .collect()
}

fn local(rt: &Runtime, field: &str) -> Value {
    rt.get(&["local".into(), field.into()])
}

fn set_time(host: &FixtureHost, seconds: f64, offset_minutes: i32) {
    host.time.set(Some(Time {
        seconds,
        offset_minutes,
    }));
}

fn frame(rt: &Runtime) -> Vec<Effect> {
    let effects = rt.tick();
    for id in nodes(rt, "Timer") {
        rt.timer(id, &Frame::root());
    }
    effects
}

const DAY: &str = r#"<View>
  <Text>{text(today())}</Text>
  <Text>{formatTime(now(), "HH:mm:ss")}</Text>
  <Text>{duration(now() - 1794699000)}</Text>
</View>"#;

#[test]
fn the_day_turns_at_the_readers_midnight() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt(DAY, host.clone());
    rt.tick();
    assert_eq!(
        texts(&rt)[..2],
        ["2026-11-14", "23:30:00"].map(String::from)
    );
    host.advance(1799.0);
    rt.tick();
    assert_eq!(
        texts(&rt)[..2],
        ["2026-11-14", "23:59:59"].map(String::from)
    );
    host.advance(1.0);
    rt.tick();
    assert_eq!(
        texts(&rt)[..2],
        ["2026-11-15", "00:00:00"].map(String::from)
    );
    assert_eq!(rt.today(), Some(20_772));
}

#[test]
fn the_widest_offsets() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 840));
    let rt = rt(DAY, host.clone());
    rt.tick();
    assert_eq!(
        texts(&rt)[..2],
        ["2026-11-15", "13:30:00"].map(String::from)
    );
    set_time(&host, T0, -720);
    rt.tick();
    assert_eq!(
        texts(&rt)[..2],
        ["2026-11-14", "11:30:00"].map(String::from)
    );
    // Only the offset changed, so the length of time since T0 did not.
    assert_eq!(texts(&rt)[2], "0:00");
    assert_eq!(rt.today(), Some(20_771));
}

#[test]
fn a_clock_set_back_shows_the_earlier_time() {
    let host = Rc::new(FixtureHost::default().with_time(T0 + 3600.0, 0));
    let rt = rt(DAY, host.clone());
    rt.tick();
    assert_eq!(
        texts(&rt),
        ["2026-11-15", "00:30:00", "1:00:00"].map(String::from)
    );
    set_time(&host, T0 - 30.0, 0);
    rt.tick();
    // The day goes back with it, and a negative length shows as zero.
    assert_eq!(
        texts(&rt),
        ["2026-11-14", "23:29:30", "0:00"].map(String::from)
    );
}

const TIMER: &str = r#"<View local={{ n: 0 }}>
  <Timer every={10} onTick={set(local.n, local.n + 1)} />
  <Text>{today() == null ? "no clock" : text(today())}</Text>
</View>"#;

#[test]
fn a_timer_keeps_the_wait_it_had_left_when_the_clock_is_set_back() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt(TIMER, host.clone());
    frame(&rt);
    host.advance(4.0);
    frame(&rt);
    // Set back an hour: six seconds were left, and six seconds are still left.
    host.advance(-3600.0);
    frame(&rt);
    assert!(rt.next_tick().is_some_and(|d| (d - 6.0).abs() < 1e-9));
    host.advance(5.0);
    frame(&rt);
    assert_eq!(local(&rt, "n"), Value::Num(0.0));
    host.advance(1.0);
    frame(&rt);
    assert_eq!(local(&rt, "n"), Value::Num(1.0));
    assert!(rt.next_tick().is_some_and(|d| (d - 10.0).abs() < 1e-9));
}

#[test]
fn a_clock_given_after_the_first_frame_starts_everything_then() {
    let host = Rc::new(FixtureHost::default());
    let rt = rt(TIMER, host.clone());
    frame(&rt);
    assert_eq!(texts(&rt), ["no clock"]);
    assert_eq!((rt.timers(), rt.next_tick(), rt.today()), (0, None, None));
    set_time(&host, T0, 60);
    frame(&rt);
    // Bindings that read the clock are computed again, and the timer counts from now.
    assert_eq!(texts(&rt), ["2026-11-15"]);
    assert_eq!(rt.timers(), 1);
    assert!(rt.next_tick().is_some_and(|d| (d - 10.0).abs() < 1e-9));
    host.advance(10.0);
    frame(&rt);
    assert_eq!(local(&rt, "n"), Value::Num(1.0));
}

#[test]
fn a_clock_taken_away_stops_the_timers_and_blanks_the_time() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt(TIMER, host.clone());
    frame(&rt);
    host.time.set(None);
    frame(&rt);
    frame(&rt);
    assert_eq!(texts(&rt), ["no clock"]);
    assert_eq!((rt.timers(), rt.next_tick()), (0, None));
    // Given again, the timer starts afresh.
    set_time(&host, T0 + 100.0, 0);
    frame(&rt);
    host.advance(9.0);
    frame(&rt);
    assert_eq!(local(&rt, "n"), Value::Num(0.0));
    host.advance(1.0);
    frame(&rt);
    assert_eq!(local(&rt, "n"), Value::Num(1.0));
}

#[test]
fn a_time_that_is_not_finite_counts_as_no_clock() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt(TIMER, host.clone());
    frame(&rt);
    set_time(&host, f64::NAN, 0);
    frame(&rt);
    assert_eq!(texts(&rt), ["no clock"]);
    set_time(&host, f64::INFINITY, 0);
    frame(&rt);
    assert_eq!(
        (texts(&rt), rt.today()),
        (vec!["no clock".to_string()], None)
    );
}

#[test]
fn a_request_timeout_keeps_the_wait_it_had_left_when_the_clock_is_set_back() {
    let src = r#"<View local={{ rows: [] }}><Button onClick={query("orders", local.rows)}>Load</Button></View>"#;
    let host = Rc::new(FixtureHost::default().with_later("orders").with_time(T0, 0));
    let rt = rt(src, host.clone());
    rt.set_request_timeout(Some(5.0));
    rt.tick();
    rt.dispatch(
        nodes(&rt, "Button")[0],
        "onClick",
        &Frame::root(),
        Value::Null,
    );
    host.advance(2.0);
    rt.tick();
    host.advance(-3600.0);
    rt.tick();
    host.advance(2.0);
    rt.tick();
    assert_eq!(rt.waiting().len(), 1);
    host.advance(1.0);
    rt.tick();
    assert!(rt.waiting().is_empty());
}

const QUERY: &str = r#"<View local={{ rows: [] }}><Button onClick={query("orders", local.rows)}>Load</Button></View>"#;

fn query_rt(host: Rc<FixtureHost>) -> Runtime {
    let rt = rt(QUERY, host);
    rt.set_request_timeout(Some(5.0));
    rt
}

fn load(rt: &Runtime) {
    rt.dispatch(
        nodes(rt, "Button")[0],
        "onClick",
        &Frame::root(),
        Value::Null,
    );
}

#[test]
fn a_request_started_after_the_clock_was_set_back_waits_its_full_timeout() {
    let host = Rc::new(FixtureHost::default().with_later("orders").with_time(T0, 0));
    let rt = query_rt(host.clone());
    rt.tick();
    // Set back before the next frame, and the request starts in between.
    host.advance(-3600.0);
    load(&rt);
    rt.tick();
    assert_eq!(rt.waiting().len(), 1);
    host.advance(4.0);
    rt.tick();
    assert_eq!(rt.waiting().len(), 1);
    host.advance(1.0);
    rt.tick();
    assert!(rt.waiting().is_empty());
}

#[test]
fn a_clock_that_comes_back_earlier_keeps_a_request_wait() {
    let host = Rc::new(FixtureHost::default().with_later("orders").with_time(T0, 0));
    let rt = query_rt(host.clone());
    rt.tick();
    load(&rt);
    host.advance(2.0);
    rt.tick();
    host.time.set(None);
    rt.tick();
    // Back an hour earlier than the last time known: three seconds are left.
    set_time(&host, T0 + 2.0 - 3600.0, 0);
    rt.tick();
    host.advance(2.0);
    rt.tick();
    assert_eq!(rt.waiting().len(), 1);
    host.advance(1.0);
    rt.tick();
    assert!(rt.waiting().is_empty());
}

#[test]
fn a_clock_set_back_across_the_whole_range_does_not_break() {
    let host = Rc::new(
        FixtureHost::default()
            .with_later("orders")
            .with_time(1e308, 0),
    );
    let rt = query_rt(host.clone());
    frame(&rt);
    load(&rt);
    set_time(&host, -1e308, 0);
    frame(&rt);
    set_time(&host, f64::NAN, 0);
    frame(&rt);
    assert_eq!(rt.today(), None);
}
