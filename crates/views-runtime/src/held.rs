// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Disabled and read-only controls. A control is disabled when its own `disabled` holds or
//! a `Field`, `Form`, `ButtonGroup` or `SplitButton` around it is disabled: a disabled group
//! disables everything inside.
//! A read-only control (`readOnly`) shows its value and keeps its place in Tab order, but
//! takes no write through its `bind` and runs no `onChange`.

use views_expr::Value;
use views_ir::NodeId;

use crate::{Frame, Runtime};

/// The containers whose `disabled` reaches the controls inside them.
pub const DISABLING: [&str; 4] = ["Field", "Form", "ButtonGroup", "SplitButton"];

impl Runtime {
    fn holds(&self, id: NodeId, prop: &str, frame: &Frame) -> bool {
        match self.eval(id, prop, frame) {
            Value::Str(s) => &*s == "true",
            v => v.truthy(),
        }
    }

    /// Whether node `id` is disabled: its own `disabled`, or that of a group in
    /// [`DISABLING`] it stands in.
    pub fn disabled(&self, id: NodeId, frame: &Frame) -> bool {
        if self.holds(id, "disabled", frame) {
            return true;
        }
        let mut at = self.doc.node(id).and_then(|n| n.parent);
        while let Some(n) = at.and_then(|p| self.doc.node(p)) {
            if DISABLING.contains(&n.tag.as_str()) && self.holds(n.id, "disabled", frame) {
                return true;
            }
            at = n.parent;
        }
        false
    }

    /// Whether the control `id` is read-only: its value is shown but not changed.
    pub fn read_only(&self, id: NodeId, frame: &Frame) -> bool {
        self.doc.node(id).is_some_and(|n| n.has("readOnly")) && self.holds(id, "readOnly", frame)
    }
}
