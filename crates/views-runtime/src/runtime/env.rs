// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The names a formula reads: loop variables first, then the state scopes and the event.

use views_expr::{self as expr, Scope, Value};

use super::{Frame, Runtime};

pub(super) struct Env<'a> {
    pub(super) rt: &'a Runtime,
    pub(super) frame: &'a Frame,
    pub(super) event: Option<&'a Value>,
}

impl Scope for Env<'_> {
    fn lookup(&self, name: &str) -> Option<Value> {
        // Only the host gives the time: a loop variable cannot stand in for the clock.
        if name == expr::CLOCK {
            let zone = self.rt.zone_name();
            return self.rt.clock.borrow().value(zone.as_deref());
        }
        if name == expr::LOCALE {
            return Some(self.rt.locale_value());
        }
        // A number is drawn only while an action runs, never for what the view shows.
        if name == expr::RANDOM {
            return self
                .event
                .and_then(|_| self.rt.next_random())
                .map(Value::Num);
        }
        if let Some(v) = self.frame.var(name) {
            return Some(v.clone());
        }
        match name {
            "local" => Some(self.rt.local.borrow().clone()),
            "saved" => Some(self.rt.saved_value()),
            "shared" => Some(self.rt.store.borrow().get()),
            "data" => Some(Value::map(self.rt.data.borrow().clone())),
            "request" => Some(self.rt.requests.borrow().value()),
            "event" => self.event.cloned(),
            crate::HOST => Some(self.rt.host_value()),
            crate::form_scope::FORM => self.rt.form_scope(self.frame),
            _ => None,
        }
    }
}
