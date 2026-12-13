// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Listening to the `shared` store, for a viewer that redraws when another viewer changes it.

use crate::{Listener, ListenerId, Runtime};

impl Runtime {
    /// Hear of every change to the `shared` store (see [`crate::SharedStore::subscribe`]).
    /// None when the store never tells; [`Runtime::sync`] at the start of a frame still picks
    /// up its changes. The listener runs while the store changes, so it must not use this
    /// runtime: it asks for a frame, whose `sync` reads the store.
    pub fn watch_shared(&self, listener: Listener) -> Option<ListenerId> {
        self.store.borrow_mut().subscribe(listener)
    }

    /// Stop a listener [`Runtime::watch_shared`] gave. Nothing happens while the store is
    /// being changed.
    pub fn unwatch_shared(&self, id: ListenerId) {
        if let Ok(mut store) = self.store.try_borrow_mut() {
            store.unsubscribe(id);
        }
    }
}
