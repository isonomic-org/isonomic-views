// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `If` and `Else` chains: an `Else` right after an `If` (or after another `Else` with a
//! `when`) shows when nothing before it in the chain showed.

use views_ir::{Kind, NodeId};

use crate::{Frame, Runtime};

/// Where a chain stands while the siblings of one parent are walked in order. Start a fresh
/// one for every list of siblings.
#[derive(Clone, Copy, Debug, Default)]
pub struct Chain {
    /// Some while a chain is open: whether one of its branches showed.
    taken: Option<bool>,
}

impl Runtime {
    /// Whether the children of `If` or `Else` node `id` show, moving `chain` along; None for
    /// any other node. Any other element ends the chain, so an `Else` after it shows nothing
    /// (the validator reports it). Text between siblings does not count.
    pub fn branch(&self, id: NodeId, frame: &Frame, chain: &mut Chain) -> Option<bool> {
        let n = self.doc.nodes.get(&id)?;
        if n.kind != Kind::Element {
            return None;
        }
        let when = || self.eval(id, "when", frame).truthy();
        match n.tag.as_str() {
            "If" => {
                let shown = when();
                chain.taken = Some(shown);
                Some(shown)
            }
            "Else" => {
                let has_when = n.has("when");
                let shown = match chain.taken {
                    Some(false) => !has_when || when(),
                    _ => false,
                };
                chain.taken = match chain.taken {
                    Some(taken) if has_when => Some(taken || shown),
                    _ => None,
                };
                Some(shown)
            }
            _ => {
                chain.taken = None;
                None
            }
        }
    }
}
