// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `saved` scope: state the host keeps for this viewer of this artifact between visits.
//!
//! It reads and writes like `local`. When the view starts, the runtime asks the host once for
//! what was saved ([`crate::Host::saved`]); the view's starting record fills in what that
//! lacks, so a field a later edit adds gets its starting value and a field the reader set is
//! kept. Writes are held for [`SAVE_AFTER`] seconds of the host's clock and sent together
//! ([`crate::Host::save`]). A host that refuses keeps nothing: `saved` then lives as long as
//! the view, as `local` does.

use views_expr::Value;

use crate::{HostError, Runtime, store::add_missing};

/// The most bytes `saved` may take, written out as JSON. A write that would pass it is
/// refused and nothing is stored.
pub const MAX_SAVED_BYTES: usize = 64 * 1024;

/// Seconds of the host's clock a write to `saved` waits, so a burst of writes is sent once.
pub const SAVE_AFTER: f64 = 1.0;

#[derive(Default)]
pub(crate) struct Saved {
    pub(crate) value: Value,
    pub(crate) init: Value,
    /// The host was asked for what it kept.
    asked: bool,
    /// The host keeps `saved`: it gave a record when asked.
    kept: bool,
    /// Written since the last save; the time of the first such write, when the host has a
    /// clock.
    dirty: Option<Option<f64>>,
}

impl Runtime {
    /// What `saved` holds.
    pub fn saved(&self) -> Value {
        self.saved_value()
    }

    pub(crate) fn saved_value(&self) -> Value {
        let s = self.more.saved.borrow();
        match &s.value {
            Value::Map(_) => s.value.clone(),
            _ => Value::empty_map(),
        }
    }

    /// Ask the host for what it kept, once, and merge the view's starting record `start`.
    pub(crate) fn merge_saved_start(&self, start: Value) {
        let mut s = self.more.saved.borrow_mut();
        if !s.asked {
            s.asked = true;
            if let Ok(v @ Value::Map(_)) = self.host.saved() {
                s.value = v;
                s.kept = true;
            } else {
                s.value = Value::empty_map();
            }
        }
        if start == s.init {
            return;
        }
        if let Some(next) = add_missing(&s.value, &start) {
            s.value = next;
        }
        s.init = start;
        drop(s);
        self.invalidate("saved");
    }

    /// Store `next` as the whole `saved` scope after a write, if it fits.
    pub(crate) fn store_saved(&self, next: Value) -> Result<(), String> {
        let bytes = next.to_json().to_string().len();
        if bytes > MAX_SAVED_BYTES {
            self.over_cap.set(true);
            return Err(format!(
                "saved may take at most {MAX_SAVED_BYTES} bytes; the write would pass it"
            ));
        }
        let now = self.host.time().map(|t| t.seconds);
        let mut s = self.more.saved.borrow_mut();
        s.value = next;
        if s.kept && s.dirty.is_none() {
            s.dirty = Some(now);
        }
        Ok(())
    }

    /// Send `saved` to the host if a write has waited [`SAVE_AFTER`] seconds by `now`, or at
    /// once when the host gives no clock. Runs at the start of each frame.
    pub(crate) fn save_if_due(&self, now: Option<f64>) {
        let due = match self.more.saved.borrow().dirty {
            Some(Some(since)) => now.is_none_or(|n| n - since >= SAVE_AFTER || n < since),
            Some(None) => true,
            None => false,
        };
        if due {
            let _ = self.save_now();
        }
    }

    /// Seconds from `now` until a waiting write to `saved` is sent, for the next frame.
    pub(crate) fn save_wait(&self, now: f64) -> Option<f64> {
        match self.more.saved.borrow().dirty {
            Some(Some(since)) => Some((since + SAVE_AFTER - now).max(0.0)),
            _ => None,
        }
    }

    /// Send what `saved` holds to the host now, whatever waits: for an app that closes the
    /// view. Nothing is sent when nothing changed or the host keeps nothing.
    pub fn save_now(&self) -> Result<(), HostError> {
        let (value, dirty) = {
            let mut s = self.more.saved.borrow_mut();
            let Some(dirty) = s.dirty.take() else {
                return Ok(());
            };
            (s.value.clone(), dirty)
        };
        // A write the host refused is still to be saved: the next call tries again.
        let saved = self.host.save(&value);
        if saved.is_err() {
            self.more.saved.borrow_mut().dirty.get_or_insert(dirty);
        }
        saved
    }

    /// Whether the host keeps `saved` between visits.
    pub fn keeps_saved(&self) -> bool {
        self.more.saved.borrow().kept
    }
}
