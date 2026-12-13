// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Change notices from a `shared` store to the viewers that hold it.

use std::rc::Rc;

/// What changed in a store: the path written (relative to `shared`; empty for the whole
/// record) and the store's version after the change.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub path: Vec<String>,
    pub version: u64,
}

impl Change {
    pub fn new(path: Vec<String>, version: u64) -> Change {
        Change { path, version }
    }
}

/// Called on every change. It runs while the store is being changed, so it must not read or
/// write the store: it only schedules a refresh (a viewer reads the store in its next frame).
pub type Listener = Rc<dyn Fn(&Change)>;

/// Names a listener so it can be removed again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ListenerId(u64);

/// The listeners of one store. A store keeps one and calls [`Listeners::tell`] after each
/// change.
#[derive(Default)]
pub struct Listeners {
    next: u64,
    all: Vec<(ListenerId, Listener)>,
}

impl std::fmt::Debug for Listeners {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Listeners")
            .field("count", &self.all.len())
            .finish()
    }
}

impl Listeners {
    pub fn add(&mut self, listener: Listener) -> ListenerId {
        self.next += 1;
        let id = ListenerId(self.next);
        self.all.push((id, listener));
        id
    }

    pub fn remove(&mut self, id: ListenerId) {
        self.all.retain(|(i, _)| *i != id);
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// Tell every listener, oldest first.
    pub fn tell(&self, change: &Change) {
        for (_, l) in &self.all {
            l(change);
        }
    }
}
