// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Props read as on or off. `disabled` holds for a control whose own `disabled` does, or
//! one inside a disabled `Field`, `Form`, `ButtonGroup` or `SplitButton`: a disabled group
//! disables all it holds. And what assistive technology hears of a read-only control.

use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::ViewPane;

/// The description a read-only box or radio carries for assistive technology. The library
/// has no read-only state for them, so it is said after the name, role and value.
pub(crate) const READ_ONLY: &str = "Read only";

impl ViewPane {
    /// Whether the prop `prop` of node `id` is on. `disabled` is also on inside a disabled
    /// group.
    pub(crate) fn flag(&self, id: NodeId, prop: &str, frame: &Frame) -> bool {
        if prop == "disabled" {
            return self.rt.disabled(id, frame);
        }
        match self.rt.eval(id, prop, frame) {
            Value::Str(s) => &*s == "true",
            v => v.truthy(),
        }
    }

    /// The description that tells assistive technology the control `id` is read-only, while
    /// it is.
    pub(crate) fn read_only_note(&self, id: NodeId, frame: &Frame) -> Option<&'static str> {
        self.rt.read_only(id, frame).then_some(READ_ONLY)
    }
}
