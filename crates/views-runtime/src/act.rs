// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The reader's acts. Every event the renderer dispatches, and every answer the reader gives
//! to a question, is one act with its own number; the requests its actions make carry it, so a
//! host can tell what the reader did from what the view did by itself, and can refuse a second
//! request of one act.

use crate::Runtime;

/// The reader's act a request comes from. Fields may be added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Act<'a> {
    /// The same for every request one act makes, and different for the next act.
    pub serial: u64,
    /// The event prop whose actions made the request (`onClick`, `onSubmit`, ...). After the
    /// reader answered a question it is still the prop of the list that asked it.
    pub prop: &'a str,
}

impl<'a> Act<'a> {
    pub fn new(serial: u64, prop: &'a str) -> Act<'a> {
        Act { serial, prop }
    }
}

/// Puts back the act that was running when the guard was made.
pub(crate) struct Acting<'a>(&'a Runtime, Option<(u64, String)>);

impl Runtime {
    /// Run what follows as a new act of the reader through `prop`, or (with `None`) as no
    /// act at all, until the returned guard is dropped.
    pub(crate) fn acting(&self, prop: Option<&str>) -> Acting<'_> {
        let mut r = self.requests.borrow_mut();
        let now = prop.map(|p| {
            r.acts += 1;
            (r.acts, p.to_string())
        });
        let was = std::mem::replace(&mut r.act, now);
        drop(r);
        Acting(self, was)
    }

    /// The act now running: none while the view runs a list by itself.
    pub(crate) fn act(&self) -> Option<(u64, String)> {
        if self.unasked.get() {
            return None;
        }
        self.requests.borrow().act.clone()
    }
}

impl Drop for Acting<'_> {
    fn drop(&mut self) {
        self.0.requests.borrow_mut().act = self.1.take();
    }
}
