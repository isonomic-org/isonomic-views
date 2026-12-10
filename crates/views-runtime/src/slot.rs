// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Slots: places in a view whose content the host draws.

use views_ir::{Diagnostic, NodeId, Severity};

use crate::{Frame, HostError, Inst, Runtime};

/// One rendered instance of a `<Slot>`: what the host is asked to draw. `node` and `inst`
/// identify the instance and stay the same while the view streams or is edited elsewhere, so
/// the host can keep its own state (an editor, undo history) for it.
/// Fields may be added; [`SlotRequest::new`] makes one, for a host's own tests.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct SlotRequest {
    pub node: NodeId,
    pub inst: Inst,
    pub name: String,
}

impl SlotRequest {
    pub fn new(node: NodeId, inst: Inst, name: impl Into<String>) -> Self {
        SlotRequest {
            node,
            inst,
            name: name.into(),
        }
    }
}

impl Runtime {
    /// Ask the host whether the slot at this node may be shown. A denial is recorded as a
    /// `host-denied` diagnostic; a slot without a name is denied without asking.
    pub fn slot(&self, id: NodeId, frame: &Frame) -> Result<SlotRequest, HostError> {
        let node = self.doc.nodes.get(&id);
        let name = node
            .and_then(|n| n.prop("name"))
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| HostError::Denied("a slot without a name".into()))?
            .to_string();
        let key = (id, "name".to_string());
        match self.host.slot(&name) {
            Ok(()) => {
                self.errors.borrow_mut().remove(&key);
                Ok(SlotRequest {
                    node: id,
                    inst: frame.inst.clone(),
                    name,
                })
            }
            Err(e) => {
                let mut d = Diagnostic::new("host-denied", Severity::Warning, e.to_string());
                if let Some(n) = node {
                    d = d.on(n);
                }
                self.errors.borrow_mut().insert(key, d);
                Err(e)
            }
        }
    }
}
