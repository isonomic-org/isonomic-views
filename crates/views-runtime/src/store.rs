// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Storage for the `shared` scope: saved with the view, identical for every viewer.

use std::{cell::RefCell, rc::Rc};

use views_expr::Value;

use crate::listen::{Change, Listener, ListenerId, Listeners};

/// Where `shared` state lives. Viewers in one process hold the same store; viewers elsewhere
/// hold copies kept in step by the host (see [`crate::SyncedStore`]).
pub trait SharedStore {
    /// The whole `shared` record.
    fn get(&self) -> Value;
    /// Replace the value at `path` (relative to `shared`).
    fn set(&mut self, path: &[String], value: Value);
    /// Add any field of `defaults` that is not set yet, at any depth: records are merged
    /// field by field. Existing values are kept, null included.
    fn init(&mut self, defaults: &Value);
    /// Increases on every change, so viewers know when to refresh.
    fn version(&self) -> u64;
    /// Hear of every change from now on, made here or arriving from elsewhere, so a viewer
    /// redraws without polling. None when the store never tells: its viewers then read it at
    /// the start of each frame only, which is what a store without this method gets.
    fn subscribe(&mut self, listener: Listener) -> Option<ListenerId> {
        let _ = listener;
        None
    }
    /// Stop telling a listener [`SharedStore::subscribe`] gave.
    fn unsubscribe(&mut self, id: ListenerId) {
        let _ = id;
    }
}

pub type SharedHandle = Rc<RefCell<dyn SharedStore>>;

/// In-memory implementation.
#[derive(Debug, Default)]
pub struct MemoryStore {
    value: Value,
    version: u64,
    listeners: Listeners,
}

impl MemoryStore {
    pub fn new() -> Self {
        MemoryStore {
            value: Value::empty_map(),
            version: 0,
            listeners: Listeners::default(),
        }
    }

    pub fn handle() -> SharedHandle {
        Rc::new(RefCell::new(MemoryStore::new()))
    }

    /// How many listeners the store tells. For tests.
    #[doc(hidden)]
    pub fn listening(&self) -> usize {
        self.listeners.len()
    }
}

impl SharedStore for MemoryStore {
    fn get(&self) -> Value {
        self.value.clone()
    }

    fn set(&mut self, path: &[String], value: Value) {
        self.value = self.value.with_path(path, value);
        self.version += 1;
        self.listeners
            .tell(&Change::new(path.to_vec(), self.version));
    }

    fn init(&mut self, defaults: &Value) {
        if let Some(next) = add_missing(&self.value, defaults) {
            self.value = next;
            self.version += 1;
            self.listeners.tell(&Change::new(Vec::new(), self.version));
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

/// `current` with every field of `start` it lacks, at any depth: a record both hold is merged
/// field by field, and any value `current` holds (null, or a value of another kind) is kept.
/// None when nothing is added.
pub(crate) fn add_missing(current: &Value, start: &Value) -> Option<Value> {
    let (Value::Map(cur), Value::Map(st)) = (current, start) else {
        return None;
    };
    let mut out = None;
    for (k, sv) in st.iter() {
        let next = match cur.get(k) {
            None => Some(sv.clone()),
            Some(cv) => add_missing(cv, sv),
        };
        if let Some(v) = next {
            out.get_or_insert_with(|| (**cur).clone())
                .insert(k.clone(), v);
        }
    }
    out.map(Value::map)
}
