// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rate caps per view over host time: notifications, questions and host requests, whether a
//! press or a timer started them. Each kind keeps the times it was let through in the last
//! `Limits::rate_window_ms`; one more past its cap is skipped with a `limit-rate` warning. The
//! window is half-open, so one more is let through exactly one window after the first. Host
//! time that goes back clears the window. Without host time only the per-list caps hold.

use std::collections::VecDeque;

use crate::Runtime;

/// What a rate cap counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rated {
    Notice,
    Question,
    Request,
}

impl Rated {
    /// The kind an action counts as, if any.
    pub(crate) fn of(action: &str) -> Option<Rated> {
        match action {
            "notify" => Some(Rated::Notice),
            "confirm" => Some(Rated::Question),
            "query" | "call" | "open" | "copy" | "download" | "print" | "ask" => {
                Some(Rated::Request)
            }
            _ => None,
        }
    }
}

/// The times each kind was let through in the current window.
#[derive(Default)]
pub(crate) struct Rate {
    at: [VecDeque<f64>; 3],
}

impl Runtime {
    /// Count one more `kind` now, or say why it is skipped when its window is full.
    pub(crate) fn rate_take(&self, kind: Rated) -> Result<(), String> {
        let Some(now) = self.clock.borrow().seconds() else {
            return Ok(());
        };
        let window = self.limits.rate_window_ms as f64 / 1000.0;
        let (cap, what) = match kind {
            Rated::Notice => (self.limits.max_notices_per_window, "notifications"),
            Rated::Question => (self.limits.max_questions_per_window, "questions"),
            Rated::Request => (self.limits.max_requests_per_window, "host requests"),
        };
        let mut rate = self.rate.borrow_mut();
        let times = &mut rate.at[kind as usize];
        if times.back().is_some_and(|t| *t > now) {
            times.clear();
        }
        while times.front().is_some_and(|t| *t <= now - window) {
            times.pop_front();
        }
        if times.len() >= cap {
            self.rate_hit.set(true);
            return Err(format!(
                "more than {cap} {what} in {} s; this one is skipped",
                views_expr::fmt_num(window)
            ));
        }
        times.push_back(now);
        Ok(())
    }
}
