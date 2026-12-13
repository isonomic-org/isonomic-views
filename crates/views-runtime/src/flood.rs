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
    /// run; one that may run is counted. Without a clock nothing is counted.
    pub(crate) fn flooded(&self, name: &str) -> Option<String> {
        if !self.unasked.get() {
            return None;
        }
        let now = self.clock.borrow().seconds()?;
        let mut f = self.flood.borrow_mut();
        let (times, most, what) = match name {
            "notify" => (&mut f.notices, MAX_UNASKED_NOTICES_PER_MINUTE, "notices"),
            "query" => (&mut f.queries, MAX_UNASKED_QUERIES_PER_MINUTE, "queries"),
            _ => return None,
        };
        // A clock set back keeps nothing from the future.
        times.retain(|t| *t > now - 60.0 && *t <= now);
        if times.len() >= most {
            return Some(format!(
                "more than {most} {what} a minute from lists nobody pressed"
            ));
        }
        times.push_back(now);
        None
    }
}
