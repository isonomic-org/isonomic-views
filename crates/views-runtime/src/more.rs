// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The state behind random numbers, the `saved` scope, undo and redo, and watchers, kept
//! together so the runtime holds one field for all of them.

use std::cell::{Cell, RefCell};

#[derive(Default)]
pub(crate) struct More {
    /// The generator `random()` draws from: seeded by the host the first time it is used.
    pub(crate) rng: Cell<Option<u64>>,
    pub(crate) saved: RefCell<crate::saved::Saved>,
    pub(crate) history: RefCell<crate::history::History>,
    pub(crate) watched: RefCell<crate::watchers::Watched>,
}
