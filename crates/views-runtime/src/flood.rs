// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Limits on what a view does by itself. A list nobody pressed (`onLoad`, a `Timer`'s
//! `onTick`) may show so many notices and start so many queries in a minute of host time; past
//! that the action is refused, as the host would refuse it, and the list goes on. A list the
//! reader started is not counted.

use std::collections::VecDeque;

use crate::Runtime;

/// Most notices the lists a view starts by itself show in a minute.
pub const MAX_UNASKED_NOTICES_PER_MINUTE: usize = 12;
/// Most `query` requests the lists a view starts by itself make in a minute.
pub const MAX_UNASKED_QUERIES_PER_MINUTE: usize = 60;

/// When the counted actions ran, in host seconds, newest last.
#[derive(Default)]
pub(crate) struct Flood {
    notices: VecDeque<f64>,
    queries: VecDeque<f64>,
}

impl Runtime {
    /// Why the action `name` of a list nobody pressed is refused, or nothing when it may
    /// run. Without a clock nothing is refused. It counts nothing: `flood_count` does, once
    /// the action has passed every other limit too.
    pub(crate) fn flooded(&self, name: &str) -> Option<String> {
        let (now, most, what) = self.flood_kind(name)?;
        let mut f = self.flood.borrow_mut();
        let times = f.times(name)?;
        // A clock set back keeps nothing from the future.
        times.retain(|t| *t > now - 60.0 && *t <= now);
        (times.len() >= most)
            .then(|| format!("more than {most} {what} a minute from lists nobody pressed"))
    }

    /// Count the action `name` of a list nobody pressed, which runs.
    pub(crate) fn flood_count(&self, name: &str) {
        if let Some((now, _, _)) = self.flood_kind(name)
            && let Some(times) = self.flood.borrow_mut().times(name)
        {
            times.push_back(now);
        }
    }

    /// The host time, the limit and its words for a counted action of a list nobody pressed.
    fn flood_kind(&self, name: &str) -> Option<(f64, usize, &'static str)> {
        if !self.unasked.get() {
            return None;
        }
        let now = self.clock.borrow().seconds()?;
        match name {
            "notify" => Some((now, MAX_UNASKED_NOTICES_PER_MINUTE, "notices")),
            "query" => Some((now, MAX_UNASKED_QUERIES_PER_MINUTE, "queries")),
            _ => None,
        }
    }
}

impl Flood {
    fn times(&mut self, name: &str) -> Option<&mut VecDeque<f64>> {
        match name {
            "notify" => Some(&mut self.notices),
            "query" => Some(&mut self.queries),
            _ => None,
        }
    }
}
