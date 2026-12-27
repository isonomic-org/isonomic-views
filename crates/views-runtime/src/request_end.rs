// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! How a request stops waiting without its answer: `cancel(name)` in an action list, a
//! timeout the host sets, or the node that started it leaving the view. In each case the
//! actions after it never run, a late answer is ignored, and the host hears of it through
//! [`Host::cancel`](crate::Host::cancel).

use views_ir::{Diagnostic, Severity};

use crate::request::Waiting;
use crate::{Effect, Runtime};

impl Runtime {
    /// Seconds of host time after which a waiting request fails with "timed out", counted
    /// from its own start and checked at each [`Runtime::tick`]; `None` (the default) waits
    /// for as long as the host takes. A time that is not a positive number is `None`. A
    /// request that began while the host gave no time counts from the first tick that has one.
    pub fn set_request_timeout(&self, seconds: Option<f64>) {
        self.requests.borrow_mut().timeout = seconds.filter(|s| s.is_finite() && *s > 0.0);
    }

    /// The timeout set by [`Runtime::set_request_timeout`].
    pub fn request_timeout(&self) -> Option<f64> {
        self.requests.borrow().timeout
    }

    /// Take out the waiting requests `pick` chooses, tell the host, and name them.
    pub(crate) fn end_waiting(&self, pick: impl Fn(&Waiting) -> bool) -> Vec<Waiting> {
        let ended: Vec<Waiting> = {
            let mut r = self.requests.borrow_mut();
            let (ended, kept) = std::mem::take(&mut r.waiting).into_iter().partition(pick);
            r.waiting = kept;
            ended
        };
        for w in &ended {
            self.host.cancel(w.ticket);
        }
        ended
    }

    fn named(ended: &[Waiting]) -> Vec<(u64, String)> {
        ended
            .iter()
            .map(|w| (w.ticket, format!("{} {}", w.kind, w.name)))
            .collect()
    }

    /// `cancel(name)`: stop waiting for every query and call of that name. Nothing waiting
    /// is no error. The request reads as neither pending nor failed.
    pub(crate) fn cancel_named(&self, name: &str) -> Effect {
        let ended = self.end_waiting(|w| w.name == name);
        for w in &ended {
            self.note_request(&w.name, w.ticket, false, None);
        }
        Effect::Cancelled {
            requests: Self::named(&ended),
        }
    }

    /// At the start of a frame: fail the requests that waited for the timeout or longer.
    pub(crate) fn end_timed_out(&self, now: f64) -> Vec<Effect> {
        for w in &mut self.requests.borrow_mut().waiting {
            w.started.get_or_insert(now);
        }
        let Some(limit) = self.requests.borrow().timeout else {
            return vec![];
        };
        let ended = self.end_waiting(|w| w.started.is_some_and(|s| now - s >= limit));
        if ended.is_empty() {
            return vec![];
        }
        let message = format!("timed out after {limit} seconds");
        for w in &ended {
            self.note_request(&w.name, w.ticket, false, Some(message.clone()));
            if let Some(id) = w.id {
                let mut d = Diagnostic::new("action", Severity::Warning, message.clone());
                if let Some(n) = self.doc.nodes.get(&id) {
                    d = d.on(n);
                }
                self.errors.borrow_mut().insert((id, w.prop.clone()), d);
            }
        }
        let mut out = vec![Effect::Cancelled {
            requests: Self::named(&ended),
        }];
        // A request that timed out failed: its node's `onError` runs.
        for w in &ended {
            if let Some(id) = w.id {
                let _by = self.started(w.unasked);
                let _act = self.acting(None);
                out.extend(self.request_ended(id, &w.prop, &w.frame, Some(Err(message.clone()))));
            }
        }
        out
    }

    /// After a new document: a request whose node has left stops waiting.
    pub(crate) fn end_orphaned(&self) {
        let ended = self.end_waiting(|w| w.id.is_some_and(|id| !self.doc.nodes.contains_key(&id)));
        for w in &ended {
            self.note_request(&w.name, w.ticket, false, None);
        }
    }
}
