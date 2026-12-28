// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The look every button shares (a `Button`, the opener of a `Menu` or a `Popover`), and the
//! groups of buttons: a `ButtonGroup`, related buttons side by side in a group named by its
//! label, and a `SplitButton`, a `Button` with its `Menu` opened from a caret beside it. Both
//! groups draw their children as they are drawn anywhere: a split button's menu is the
//! `Menu` itself, whose opener shows only the caret (see [`ViewPane::opener`]).

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{
        Sizable,
        button::{Button, ButtonVariants},
        h_flex,
    },
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::ViewPane;

/// `b` with the look `variant` and the size `size` a view gives a button. A link-look button
/// stays a button for assistive technology.
pub(crate) fn looks(b: Button, variant: Option<&str>, size: Option<&str>) -> Button {
    let b = match variant {
        Some("primary") => b.primary(),
        Some("danger") => b.danger(),
        Some("ghost") => b.ghost(),
        Some("outline") => b.outline(),
        Some("link") => b.link().role(Role::Button),
        _ => b,
    };
    match size {
        Some("sm") => b.small(),
        Some("lg") => b.large(),
        _ => b,
    }
}

impl ViewPane {
    /// The `Button` a `SplitButton` gives its `Menu` node `id`, when it stands in one.
    pub(crate) fn split_main(&self, id: NodeId) -> Option<NodeId> {
        let doc = self.rt.doc();
        let n = doc.node(id).filter(|n| n.is("Menu"))?;
        let split = doc.node(n.parent?).filter(|p| p.is("SplitButton"))?;
        split
            .children
            .iter()
            .copied()
            .find(|k| doc.node(*k).is_some_and(|k| k.is("Button")))
    }

    /// A `ButtonGroup` or a `SplitButton`: its children in a row, in a group. A button
    /// group is named by its label; a split button by its button's.
    pub(crate) fn button_row(
        &mut self,
        id: NodeId,
        frame: &Frame,
        split: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let kids = self.kids(id, frame, window, cx);
        let name = if split {
            let doc = self.rt.doc();
            let main = doc.node(id).and_then(|n| {
                n.children
                    .iter()
                    .copied()
                    .find(|k| doc.node(*k).is_some_and(|k| k.is("Button")))
            });
            main.map(|b| {
                self.name(b, frame)
                    .unwrap_or_else(|| self.rt.text(b, frame))
            })
        } else {
            self.name(id, frame)
        };
        let row = h_flex()
            .id(self.eid_as("group", id, frame))
            .test_support()
            .role(Role::Group)
            .flex_wrap()
            .children(kids);
        let row = if split { row.gap_px() } else { row.gap_1() };
        let row = match name.filter(|n| !n.trim().is_empty()) {
            Some(n) => row.aria_label(n),
            None => row,
        };
        self.natural(id, row.into_any_element())
    }
}
