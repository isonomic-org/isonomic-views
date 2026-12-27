// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `focus(key)` and `scrollTo(key)`: move the focus to, or bring into sight, the element whose
//! `key` is the one named. The runtime finds the element; the renderer moves the focus or
//! scrolls the areas around it. A key no element has, or one that has not streamed in yet,
//! does nothing and leaves a warning. Only the reader's own act may move the focus, so a
//! list the view runs by itself (`onLoad`, a timer, a watcher) cannot take it from where the
//! reader is.

use views_expr::Value;
use views_ir::{Kind, NodeId};

use crate::{Effect, Frame, Runtime};

impl Runtime {
    /// The first element, in document order, whose `key` is `key`: written as text, or a
    /// formula outside any `For` that gives it.
    pub fn keyed(&self, key: &str) -> Option<NodeId> {
        self.doc.preorder().into_iter().find(|id| {
            let n = &self.doc.nodes[id];
            if n.kind != Kind::Element {
                return false;
            }
            match n.props.get("key") {
                Some(lit) => lit == key,
                None => {
                    n.bindings.contains_key("key")
                        && !self.doc.ancestors(*id).any(|a| a.tag == "For")
                        && self.eval(*id, "key", &Frame::root()).to_text() == key
                }
            }
        })
    }

    pub(crate) fn aim(&self, key: &Value, focus: bool) -> Result<Effect, String> {
        let key = key.to_text();
        if key.trim().is_empty() {
            return Err("name the key of an element".into());
        }
        if focus && self.unasked.get() {
            return Err("only the reader's own press may move the focus".into());
        }
        let Some(node) = self.keyed(&key) else {
            return Err(format!("no element has key '{key}'"));
        };
        Ok(if focus {
            Effect::Focus { key, node }
        } else {
            Effect::Scroll { key, node }
        })
    }
}
