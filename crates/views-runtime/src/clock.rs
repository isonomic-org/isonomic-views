// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The time of a frame, and the `Timer` component.
//!
//! The runtime holds no clock. Once per frame the renderer calls [`Runtime::tick`], which asks
//! the host for the time; every formula in that frame sees that one value. A `Timer` runs
//! while the renderer keeps naming it with [`Runtime::timer`], so one inside a hidden branch
//! stops, and starts afresh when it is shown again.

use std::collections::BTreeMap;

use views_expr::Value;
use views_ir::{Diagnostic, NodeId, Severity};

use crate::{Effect, Frame, Inst, Runtime};

mod reach;

/// The shortest period of a `Timer` by default, in seconds (`Limits::min_timer_ms`).
pub const MIN_TIMER_SECONDS: f64 = 0.1;
/// Most timers one view runs at once by default (`Limits::max_timers`).
pub const MAX_TIMERS: usize = 16;

/// What a host knows of the time. Make one with [`Time::new`]; fields may be added.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Time {
    /// Seconds since 1970-01-01 in UTC.
    pub seconds: f64,
    /// The reader's offset from UTC, in minutes (east is positive).
    pub offset_minutes: i32,
}

impl Time {
    /// `seconds` since 1970-01-01 in UTC, and the reader's offset from UTC in minutes (east
    /// is positive).
    pub fn new(seconds: f64, offset_minutes: i32) -> Self {
        Time {
            seconds,
            offset_minutes,
        }
    }
}

struct Running {
    due: f64,
    /// The period the due time was set with.
    every: f64,
    fired: u64,
    /// Named by the renderer since the last tick.
    met: bool,
    frame: Frame,
}

#[derive(Default)]
pub(crate) struct Clock {
    time: Option<Time>,
    /// The last time a frame had, kept while the host gives none.
    last: Option<f64>,
    timers: BTreeMap<(NodeId, Inst), Running>,
}

impl Clock {
    /// What `today()` and `now()` read, with the name of the reader's zone if known.
    pub fn value(&self, zone: Option<&str>) -> Option<Value> {
        self.time
            .map(|t| views_expr::clock_value_in(t.seconds, t.offset_minutes, zone))
    }

    /// The seconds of the current frame, if it has a time.
    pub(crate) fn seconds(&self) -> Option<f64> {
        self.time.map(|t| t.seconds)
    }
}

impl Runtime {
    /// The reader's day at the last frame, as days since 1970-01-01, the day `today()` gives.
    /// Nothing while the host gives no time.
    pub fn today(&self) -> Option<i64> {
        let t = self.clock.borrow().time?;
        let local = t.seconds + f64::from(t.offset_minutes) * 60.0;
        local.is_finite().then(|| (local / 86_400.0).floor() as i64)
    }

    /// Start a frame: take the time from the host, stop the timers that were not shown in
    /// the last frame or are hidden since, and run `onTick` of those that are due, in
    /// document order. A timer that is late by several periods fires once. When the time
    /// moved backwards, timers and request timeouts keep the wait they had left. Nobody
    /// pressed anything, so these lists stand as `onLoad` does: no `call` and no `open`
    /// without a `confirm` first.
    pub fn tick(&self) -> Vec<Effect> {
        self.refresh_context();
        let time = self.host.time().filter(|t| t.seconds.is_finite());
        // No formula runs while the clock is borrowed: one may read the clock itself.
        let (moved, late, back) = {
            let mut c = self.clock.borrow_mut();
            let moved = c.time != time;
            // A clock set back keeps each wait as long as it had left.
            // Measured from the last time known, also across frames without one.
            let back = match (c.last, time) {
                (Some(was), Some(is)) if is.seconds < was => (was - is.seconds).min(f64::MAX),
                _ => 0.0,
            };
            if let Some(t) = time {
                c.last = Some(t.seconds);
            }
            for t in c.timers.values_mut() {
                t.due -= back;
            }
            c.time = time;
            c.timers
                .retain(|(id, _), t| t.met && self.doc.nodes.contains_key(id));
            let now = time.map_or(f64::NEG_INFINITY, |t| t.seconds);
            let mut late = Vec::new();
            for (key, t) in c.timers.iter_mut() {
                t.met = false;
                if t.due <= now {
                    t.fired += 1;
                    late.push((key.clone(), t.frame.clone(), t.fired));
                }
            }
            (moved, late, back)
        };
        if back > 0.0 {
            for w in &mut self.requests.borrow_mut().waiting {
                if let Some(s) = w.started.as_mut() {
                    *s -= back;
                }
            }
        }
        if moved {
            self.invalidate(views_expr::CLOCK);
        }
        self.save_if_due(time.map(|t| t.seconds));
        let Some(now) = time.map(|t| t.seconds) else {
            return self.run_watchers();
        };
        let mut out = self.end_timed_out(now);
        let _by = self.started(true);
        // Due timers run in document order, loop rows in the order of their list. One hidden
        // since the last frame, by its branch or its row leaving the list, stops here.
        let mut rows = reach::Rows::new();
        let mut due: Vec<_> = late
            .into_iter()
            .filter_map(
                |(key, frame, n)| match self.reach(key.0, &frame, &mut rows) {
                    Some(r) => Some((r.order, key, n)),
                    None => {
                        self.clock.borrow_mut().timers.remove(&key);
                        None
                    }
                },
            )
            .collect();
        due.sort_by(|a, b| a.0.cmp(&b.0));
        for (_, key, n) in due {
            // Looked at again just before it runs: a timer that ran before it in this frame
            // may have hidden it, and a pause written since the last frame holds.
            let last = self
                .clock
                .borrow()
                .timers
                .get(&key)
                .map(|t| t.frame.clone());
            let shown = last.and_then(|f| self.reach(key.0, &f, &mut rows));
            let Some(frame) = shown.map(|r| r.frame).filter(|f| self.timer_on(key.0, f)) else {
                self.clock.borrow_mut().timers.remove(&key);
                continue;
            };
            let once = !repeats(&self.eval(key.0, "repeat", &frame));
            let every = self.period(key.0, &frame);
            let next = match every {
                Some(every) if !once => now + every,
                _ => f64::INFINITY,
            };
            if let Some(t) = self.clock.borrow_mut().timers.get_mut(&key) {
                t.due = next;
                t.every = every.unwrap_or(t.every);
                t.frame = frame.clone();
            }
            out.extend(self.dispatch_list(key.0, "onTick", &frame, Value::Num(n as f64)));
            // What it wrote may move the rows of a list.
            rows.clear();
        }
        out.extend(self.run_watchers());
        out
    }

    /// The `Timer` node `id` is shown in this frame. A new one starts counting from now. A
    /// running one whose `every` changed starts a fresh period from now and keeps its count;
    /// one whose `every` is no longer a positive number stops.
    pub fn timer(&self, id: NodeId, frame: &Frame) {
        let running = self.timer_on(id, frame);
        let every = self.period(id, frame);
        let key = (id, frame.inst.clone());
        let mut c = self.clock.borrow_mut();
        let Some(now) = c.time.map(|t| t.seconds) else {
            return;
        };
        if !running {
            c.timers.remove(&key);
            return;
        }
        if let Some(t) = c.timers.get_mut(&key) {
            let Some(every) = every else {
                c.timers.remove(&key);
                return;
            };
            t.met = true;
            t.frame = frame.clone();
            // A one-shot timer that has run stays spent.
            if every != t.every && t.due.is_finite() {
                t.every = every;
                t.due = now + every;
            }
            return;
        }
        let Some(every) = every else {
            return;
        };
        // A one-shot timer that has run keeps no place.
        let most = self.limits.max_timers;
        if c.timers.values().filter(|t| t.due.is_finite()).count() >= most {
            drop(c);
            let mut d = Diagnostic::new(
                "limit",
                Severity::Warning,
                format!("more than {most} timers; this one does not run"),
            )
            .with_limit(views_ir::LimitKind::Timers);
            if let Some(n) = self.doc.nodes.get(&id) {
                d = d.on(n);
            }
            self.errors.borrow_mut().insert((id, "every".into()), d);
            return;
        }
        // A timer that has a place now no longer carries the warning that it had none.
        self.errors.borrow_mut().remove(&(id, "every".to_string()));
        c.timers.insert(
            key,
            Running {
                due: now + every,
                every,
                fired: 0,
                met: true,
                frame: frame.clone(),
            },
        );
    }

    /// The period of a timer in seconds, held to the shortest allowed; nothing when `every`
    /// is not a positive number.
    fn period(&self, id: NodeId, frame: &Frame) -> Option<f64> {
        let every = match self.eval(id, "every", frame) {
            Value::Str(s) => s.trim().parse::<f64>().ok(),
            v => v.as_num(),
        };
        every
            .filter(|e| e.is_finite() && *e > 0.0)
            .map(|e| e.max(self.limits.min_timer_seconds()))
    }

    /// Whether `running` lets the timer run: missing, `null` or truthy, but not the text
    /// `"false"`.
    fn timer_on(&self, id: NodeId, frame: &Frame) -> bool {
        match self.eval(id, "running", frame) {
            Value::Null => true,
            Value::Str(s) if s.trim() == "false" => false,
            v => v.truthy(),
        }
    }

    /// Seconds from this frame's time to the next timer that is due, for the renderer to ask
    /// for a frame then. Nothing when no timer runs.
    pub fn next_tick(&self) -> Option<f64> {
        let c = self.clock.borrow();
        let now = c.time?.seconds;
        c.timers
            .values()
            .filter(|t| t.met && t.due.is_finite())
            .map(|t| (t.due - now).max(0.0))
            .chain(self.save_wait(now))
            .reduce(f64::min)
    }

    /// How many timers run.
    pub fn timers(&self) -> usize {
        self.clock.borrow().timers.len()
    }
}

/// Whether `repeat` asks for more than one run: anything but `false` or the text `"false"`.
fn repeats(v: &Value) -> bool {
    !matches!(v, Value::Bool(false)) && !matches!(v, Value::Str(s) if s.trim() == "false")
}
