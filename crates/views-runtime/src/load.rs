// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Actions a view runs by itself when it is first shown: `onLoad` on the root.
//!
//! Nobody pressed anything, so such a list may read and show (`set`, `query`, `notify`,
//! `confirm`) but may not `call` a function or `open` something. What follows a `confirm` the
//! reader agreed to is theirs and may do both.

use views_expr::Value;
use views_ir::Kind;

use crate::{Effect, Frame, Runtime};

/// The event prop of the root that runs when the view is first shown.
pub const ON_LOAD: &str = "onLoad";

/// Why a `call` or an `open` did not run.
pub(crate) const UNASKED: &str =
    "the reader has not pressed anything yet; ask with confirm(...) first";

impl Runtime {
    /// Run the root's `onLoad` actions, once in the life of this runtime. Nothing happens
    /// until the root's opening tag has fully arrived (it has a child, or it is closed), and
    /// nothing happens again after that, whatever is streamed or edited later.
    pub fn load(&self) -> Vec<Effect> {
        if self.loaded.get() {
            return vec![];
        }
        let Some(root) = self.doc.root_node() else {
            return vec![];
        };
        if root.kind != Kind::Element || (root.children.is_empty() && !root.complete) {
            return vec![];
        }
        self.loaded.set(true);
        let _by = self.started(true);
        self.dispatch_list(root.id, ON_LOAD, &Frame::root(), Value::Null)
    }

    /// Whether [`Runtime::load`] has run.
    pub fn loaded(&self) -> bool {
        self.loaded.get()
    }
}
