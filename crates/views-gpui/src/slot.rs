// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `<Slot>`: a place in the view whose content the host draws. The runtime asks the host
//! whether the slot may be shown; the pane then asks its [`SlotContent`] for the element.

use ui::{
    AnyElement, App, Context, IntoElement, ParentElement, Styled, Window, component::skeleton::Skeleton,
    div, px,
};
use views_runtime::{Frame, SlotRequest};

use crate::{ViewPane, style};

/// Draws the content of granted slots. The host keeps whatever state the content needs (an
/// editor, its undo history) keyed by the request, whose node ID and loop instance stay the
/// same while the view streams or is edited elsewhere.
pub trait SlotContent {
    /// The element for this slot, or None while there is nothing to show yet.
    fn element(
        &mut self,
        request: &SlotRequest,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement>;
}

impl ViewPane {
    /// Set what draws granted slots. Without one, a granted slot shows a placeholder.
    pub fn set_slot_content(&mut self, content: Box<dyn SlotContent>) {
        self.slot_content = Some(content);
    }

    /// The slots shown in the last frame, in document order. A host can drop the state of
    /// any slot that is no longer listed.
    pub fn slots_shown(&self) -> &[SlotRequest] {
        &self.slots_shown
    }

    pub(crate) fn slot_el(
        &mut self,
        id: views_ir::NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let height = self.s(id, "height", frame).unwrap_or_else(|| "sm".into());
        let class = self.class(id);
        let req = match self.rt.slot(id, frame) {
            Ok(r) => r,
            Err(_) => {
                self.note(id, frame, "slot denied");
                let e = div()
                    .w_full()
                    .px_3()
                    .py_2()
                    .border_1()
                    .border_color(theme.border)
                    .rounded(theme.radius)
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child("This content is not available here.");
                return style::apply(e, class.as_deref(), cx).into_any_element();
            }
        };
        self.note(id, frame, &format!("slot {}", req.name));
        let mut content = self.slot_content.take();
        let drawn = content
            .as_mut()
            .and_then(|c| c.element(&req, window, cx));
        self.slot_content = content;
        self.slots_shown.push(req);
        let body = match drawn {
            Some(el) => el,
            None => Skeleton::new()
                .w_full()
                .h(px(views_catalog::size_px(&height)))
                .rounded(theme.radius)
                .into_any_element(),
        };
        style::apply(div().w_full(), class.as_deref(), cx)
            .child(body)
            .into_any_element()
    }
}
