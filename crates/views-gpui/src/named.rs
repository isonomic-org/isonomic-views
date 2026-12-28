// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessible names: a control's `label` is the name assistive technology reads for it.
//! Every form control takes its name directly, on the control's own node; a segmented control
//! and a colour picker's swatches, which take no shared name, sit in a group that carries it.

use ui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Role, StatefulInteractiveElement,
    TestSupportExt, div,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::ViewPane;

impl ViewPane {
    /// The accessible name of a control: its `label`, when it has one.
    pub(crate) fn name(&self, id: NodeId, frame: &Frame) -> Option<String> {
        self.s(id, "label", frame).filter(|l| !l.trim().is_empty())
    }

    /// `el` in a group named by the control's `label`; `el` alone when it has none.
    pub(crate) fn named_group(&self, id: NodeId, frame: &Frame, el: AnyElement) -> AnyElement {
        let Some(name) = self.name(id, frame) else {
            return el;
        };
        let group = div()
            .id(self.eid_as("name", id, frame))
            .test_support()
            .role(Role::Group)
            .aria_label(name);
        // The help of the group, or its error, describes it.
        let group = match self.described(id, frame) {
            Some(d) => group.aria_description(d),
            None => group,
        };
        group.child(el).into_any_element()
    }
}
