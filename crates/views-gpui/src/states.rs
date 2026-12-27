// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Props read as on or off. `disabled` holds for a control whose own `disabled` does, or
//! one inside a disabled `Field` or `Form`: a disabled group disables all it holds.

use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::ViewPane;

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
}
