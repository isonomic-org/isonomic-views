// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The phase of a timer whose `every` changes while it runs, or whose `running` is toggled:
//! a new `every` starts a fresh period from the frame it is seen in and keeps the run count;
//! an `every` that is no longer a positive number stops the timer; a resume starts a fresh
//! period and counts from 1 again.

use std::rc::Rc;

use views_ir::{Doc, Limits};
use views_runtime::{FixtureHost, Frame, MemoryStore, Runtime, Value};

/// 2026-11-14 23:30:00 UTC.
const T0: f64 = 1_794_699_000.0;

fn local(rt: &Runtime, field: &str) -> Value {
    rt.get(&["local".into(), field.into()])
}

/// One frame: tick, then name every timer of the view.
fn frame(rt: &Runtime) {
    rt.tick();
    let timers: Vec<_> = rt
        .doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == "Timer")
        .collect();
    for id in timers {
        rt.timer(id, &Frame::root());
    }
}

const SRC: &str = r#"<View local={{ e: 10, on: true, n: 0, seen: [] }}><Timer every={local.e} running={local.on} onTick={set(local.n, local.n + 1); append(local.seen, event)} /></View>"#;

struct Fixture {
    rt: Runtime,
    host: Rc<FixtureHost>,
}

impl Fixture {
    fn new(every: f64) -> Self {
        let host = Rc::new(FixtureHost::default().with_time(T0, 0));
        let rt = Runtime::new(
            Doc::parse(SRC, &Limits::default()),
            host.clone(),
            MemoryStore::handle(),
            Limits::default(),
        );
        let f = Fixture { rt, host };
        f.put("e", Value::Num(every));
        f.frame();
        f
    }

    fn frame(&self) {
        frame(&self.rt);
    }

    /// Move the clock `seconds` in frames of 0.5 s.
    fn pass(&self, seconds: f64) {
        let steps = (seconds / 0.5).round() as usize;
        for _ in 0..steps {
            self.host.advance(0.5);
            self.frame();
        }
    }

    fn put(&self, field: &str, v: Value) {
        self.rt
            .set(&["local".into(), field.into()], v)
            .expect("set");
    }

    fn n(&self) -> f64 {
        self.rt
            .get(&["local".into(), "n".into()])
            .as_num()
            .expect("number")
    }
}

/// Given a running 10 s timer, when `every` becomes 1 at 0.5 s, then it next runs at 1.5 s, one new period after the change, not at 10 s.
#[test]
fn a_shorter_period_restarts_from_the_change() {
    let f = Fixture::new(10.0);
    f.pass(0.5);
    f.put("e", Value::Num(1.0));
    f.frame();
    f.pass(0.5);
    assert_eq!(f.n(), 0.0);
    f.pass(0.5);
    assert_eq!(f.n(), 1.0);
}

/// Given a running 10 s timer, when `every` becomes 20 at 5 s, then it does not run at 10 s and runs first at 25 s.
#[test]
fn a_longer_period_restarts_from_the_change() {
    let f = Fixture::new(10.0);
    f.pass(5.0);
    f.put("e", Value::Num(20.0));
    f.frame();
    f.pass(19.5);
    assert_eq!(f.n(), 0.0);
    f.pass(0.5);
    assert_eq!(f.n(), 1.0);
}

/// Given a running 1 s timer, when `every` becomes null at 0.5 s, then it does not run at 1 s, holds no place and asks for no frame.
#[test]
fn a_period_that_is_no_longer_a_number_stops_the_timer() {
    let f = Fixture::new(1.0);
    f.pass(0.5);
    f.put("e", Value::Null);
    f.frame();
    f.pass(5.0);
    assert_eq!(f.n(), 0.0);
    assert_eq!((f.rt.timers(), f.rt.next_tick()), (0, None));
}

/// Given a 2 s timer that has run twice, when it is paused for 7 s and resumed, then it runs 2 s after the resume and `event` counts from 1 again.
#[test]
fn a_resume_starts_a_fresh_period_and_counts_from_one() {
    let f = Fixture::new(2.0);
    f.pass(4.0);
    assert_eq!(f.n(), 2.0);
    f.put("on", Value::Bool(false));
    f.frame();
    f.pass(7.0);
    f.put("on", Value::Bool(true));
    f.frame();
    f.pass(1.5);
    assert_eq!(f.n(), 2.0);
    f.pass(0.5);
    assert_eq!(f.n(), 3.0);
    let seen = f.rt.get(&["local".into(), "seen".into()]);
    assert_eq!(seen, Value::list([1.0, 2.0, 1.0].map(Value::Num).to_vec()));
}

/// Given a 2 s timer, when `every` is written again with the same value at 1 s, then nothing restarts and it runs at 2 s.
#[test]
fn writing_the_same_period_again_keeps_the_phase() {
    let f = Fixture::new(2.0);
    f.pass(1.0);
    f.put("e", Value::Num(2.0));
    f.frame();
    f.pass(1.0);
    assert_eq!(f.n(), 1.0);
}

/// Given a timer whose `every` is changed at random among 0.5, 1, 2 and 4 s, when 400 frames pass 0.5 s apart, then it never runs sooner than the current period after its last change or run.
#[test]
fn a_timer_never_runs_sooner_than_its_current_period() {
    let f = Fixture::new(1.0);
    let mut every = 1.0;
    let mut since = 0.0_f64;
    let mut seed = 11_u32;
    for step in 0..400 {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        if (seed >> 16).is_multiple_of(5) {
            let next = [0.5, 1.0, 2.0, 4.0][((seed >> 8) % 4) as usize];
            if next != every {
                every = next;
                since = 0.0;
                f.put("e", Value::Num(every));
                f.frame();
            }
        }
        let before = f.n();
        f.pass(0.5);
        since += 0.5;
        if f.n() != before {
            assert!(
                since + 1e-9 >= every,
                "step {step}: ran {since} s after the change, period {every}"
            );
            since = 0.0;
        }
    }
}

/// Given a 1 s timer that has run three times, when `every` becomes 2, then the next run has `event` 4: the count is kept across a period change.
#[test]
fn the_run_count_is_kept_across_a_new_period() {
    let src = r#"<View local={{ e: 1, n: 0, last: 0 }}><Timer every={local.e} onTick={set(local.n, local.n + 1); set(local.last, event)} /></View>"#;
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = Runtime::new(
        Doc::parse(src, &Limits::default()),
        host.clone(),
        MemoryStore::handle(),
        Limits::default(),
    );
    frame(&rt);
    for _ in 0..6 {
        host.advance(0.5);
        frame(&rt);
    }
    assert_eq!(local(&rt, "last"), Value::Num(3.0));
    rt.set(&["local".into(), "e".into()], Value::Num(2.0))
        .expect("set");
    frame(&rt);
    for _ in 0..8 {
        host.advance(0.5);
        frame(&rt);
        if local(&rt, "n") != Value::Num(3.0) {
            break;
        }
    }
    assert_eq!(
        (local(&rt, "n"), local(&rt, "last")),
        (Value::Num(4.0), Value::Num(4.0))
    );
}
