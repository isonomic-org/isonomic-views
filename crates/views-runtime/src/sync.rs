// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A `shared` store kept in step with copies in other processes. It never talks to anything
//! itself: the host carries its writes to the other copies ([`SyncedStore::take_outgoing`])
//! and hands it theirs ([`SyncedStore::receive`]), over whatever channel the host owns.
//!
//! Every write carries a [`Stamp`]: a counter that moves past every stamp the copy has seen,
//! and the copy's own replica number to break ties. The rules for writes that cross:
//!
//! - Of two writes to the same path, the one with the greater stamp wins, wherever it was made
//!   and in whichever order the copies hear them.
//! - A write to a path replaces everything under it that has a smaller stamp; a write under a
//!   path with a greater stamp than the write above it is kept on top of it.
//! - The starting record (`init`) only adds fields that are missing, so it never undoes a write.
//!
//! So two copies that have heard the same writes hold the same value, and hearing a write
//! twice changes nothing.

use views_expr::Value;

use crate::{
    SharedStore,
    listen::{Change, Listener, ListenerId, Listeners},
    store::add_missing,
};

/// The greatest clock a write may carry; a write from elsewhere past it is ignored.
pub const MAX_CLOCK: u64 = u64::MAX / 2;

/// Orders writes: by `clock`, then by `replica`.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stamp {
    pub clock: u64,
    pub replica: u64,
}

impl Stamp {
    pub fn new(clock: u64, replica: u64) -> Stamp {
        Stamp { clock, replica }
    }
}

/// What a write does.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum WriteKind {
    /// Replace the value at the path.
    Set,
    /// Add the fields of the value that are missing, at any depth (the starting record).
    Fill,
}

/// One write to `shared`, as it travels between copies.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub struct Write {
    pub path: Vec<String>,
    pub value: Value,
    pub kind: WriteKind,
    pub stamp: Stamp,
}

impl Write {
    /// Replace the value at `path` (relative to `shared`).
    pub fn set(path: Vec<String>, value: Value, stamp: Stamp) -> Write {
        Write {
            path,
            value,
            kind: WriteKind::Set,
            stamp,
        }
    }

    /// Add the fields of `defaults` that are missing.
    pub fn fill(defaults: Value, stamp: Stamp) -> Write {
        Write {
            path: Vec::new(),
            value: defaults,
            kind: WriteKind::Fill,
            stamp,
        }
    }

    /// Whether `other` takes this write's place: it sets this path or one above it, later.
    fn hidden_by(&self, other: &Write) -> bool {
        other.kind == WriteKind::Set
            && other.stamp > self.stamp
            && self.path.starts_with(&other.path)
    }
}

/// A [`SharedStore`] that keeps in step with copies elsewhere through the host.
#[derive(Debug)]
pub struct SyncedStore {
    replica: u64,
    clock: u64,
    /// The writes that still count, by stamp.
    writes: Vec<Write>,
    value: Value,
    version: u64,
    outgoing: Vec<Write>,
    listeners: Listeners,
}

impl SyncedStore {
    /// An empty store for the copy numbered `replica`. Give every copy of a view's shared
    /// state its own number, never one an earlier copy used, unless this copy first takes in
    /// that copy's writes: two writes with the same stamp are taken as one.
    pub fn new(replica: u64) -> SyncedStore {
        SyncedStore {
            replica,
            clock: 0,
            writes: Vec::new(),
            value: Value::empty_map(),
            version: 0,
            outgoing: Vec::new(),
            listeners: Listeners::default(),
        }
    }

    /// A store to hand a viewer; it coerces to a [`crate::SharedHandle`] with `.clone()`.
    pub fn handle(replica: u64) -> std::rc::Rc<std::cell::RefCell<SyncedStore>> {
        std::rc::Rc::new(std::cell::RefCell::new(SyncedStore::new(replica)))
    }

    /// The writes made here since the last call, oldest first, for the host to send to the
    /// other copies.
    pub fn take_outgoing(&mut self) -> Vec<Write> {
        std::mem::take(&mut self.outgoing)
    }

    /// Every write that still counts, oldest first: what a copy that joins late needs.
    pub fn writes(&self) -> &[Write] {
        &self.writes
    }

    /// Take in writes from other copies. True if the value changed. Listeners hear of each
    /// write that counts.
    pub fn receive(&mut self, writes: impl IntoIterator<Item = Write>) -> bool {
        let before = self.value.clone();
        let mut heard = Vec::new();
        for w in writes {
            // A clock this far on can only be a broken copy; taking it would stop this copy's
            // own clock.
            if w.stamp.clock > MAX_CLOCK {
                continue;
            }
            self.clock = self.clock.max(w.stamp.clock);
            let path = w.path.clone();
            if self.take(w) {
                heard.push(path);
            }
        }
        if heard.is_empty() {
            return false;
        }
        self.rebuild();
        let changed = self.value != before;
        if changed {
            self.version += 1;
            for path in heard {
                self.listeners.tell(&Change::new(path, self.version));
            }
        }
        changed
    }

    /// Keep `w` unless it is known or a later write hides it. True if kept.
    fn take(&mut self, w: Write) -> bool {
        if self
            .writes
            .iter()
            .any(|o| o.stamp == w.stamp || w.hidden_by(o))
        {
            return false;
        }
        self.writes.retain(|o| !o.hidden_by(&w));
        let at = self.writes.partition_point(|o| o.stamp < w.stamp);
        self.writes.insert(at, w);
        true
    }

    /// The value from the writes that count, oldest first.
    fn rebuild(&mut self) {
        let mut v = Value::empty_map();
        for w in &self.writes {
            v = match w.kind {
                WriteKind::Set => v.with_path(&w.path, w.value.clone()),
                WriteKind::Fill => add_missing(&v, &w.value).unwrap_or(v),
            };
        }
        self.value = v;
    }

    /// Make a write here: stamp it, keep it, queue it for the others and tell the listeners.
    fn local(&mut self, w: impl FnOnce(Stamp) -> Write) {
        self.clock = (self.clock + 1).min(MAX_CLOCK);
        let w = w(Stamp::new(self.clock, self.replica));
        let path = w.path.clone();
        self.take(w.clone());
        self.outgoing.push(w);
        self.rebuild();
        self.version += 1;
        self.listeners.tell(&Change::new(path, self.version));
    }
}

impl SharedStore for SyncedStore {
    fn get(&self) -> Value {
        self.value.clone()
    }

    fn set(&mut self, path: &[String], value: Value) {
        self.local(|stamp| Write::set(path.to_vec(), value, stamp));
    }

    fn init(&mut self, defaults: &Value) {
        if add_missing(&self.value, defaults).is_some() {
            let defaults = defaults.clone();
            self.local(|stamp| Write::fill(defaults, stamp));
        }
    }

    fn version(&self) -> u64 {
        self.version
    }

    fn subscribe(&mut self, listener: Listener) -> Option<ListenerId> {
        Some(self.listeners.add(listener))
    }

    fn unsubscribe(&mut self, id: ListenerId) {
        self.listeners.remove(id);
    }
}
