// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `<Slot>`: a place in the view whose content the host draws. The runtime asks the host
//! whether the slot may be shown; the pane then asks its [`SlotContent`] for the element.

use ui::{
    AnyElement, App, Context, Div, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, component::skeleton::Skeleton, div,
    px,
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
        // Runs of spaces and line breaks read as one space, in the name and the notice.
        let label = self
            .name(id, frame)
            .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "));
        let req = match self.rt.slot(id, frame) {
            Ok(r) => r,
            Err(_) => {
                let notice = denied_notice(label.as_deref());
                self.note(id, frame, &notice);
                let e = div()
                    .w_full()
                    .px_3()
                    .py_2()
                    .border_1()
                    .border_color(theme.border)
                    .rounded(theme.radius)
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(notice);
                let e = self.classed(e, class.as_deref(), cx);
                return self.slot_group(id, frame, label, e);
            }
        };
        self.note(id, frame, &format!("slot {}", req.name));
        let mut content = self.slot_content.take();
        let drawn = content.as_mut().and_then(|c| c.element(&req, window, cx));
        self.slot_content = content;
        self.slots_shown.push(req);
        // With a ratio the box keeps it before and after the content comes, and the
        // content is laid out inside it; otherwise the height is kept until it comes.
        let ratio = self
            .s(id, "ratio", frame)
            .as_deref()
            .and_then(crate::image::ratio);
        let body = match drawn {
            Some(el) => el,
            None => {
                let s = Skeleton::new().w_full().rounded(theme.radius);
                match ratio {
                    Some(_) => s.h_full(),
                    None => s.h(px(views_catalog::size_px(&height))),
                }
                .into_any_element()
            }
        };
        let mut e = div().w_full();
        if let Some(r) = ratio {
            e = e.aspect_ratio(r).overflow_hidden();
        }
        let e = self.classed(e, class.as_deref(), cx).child(body);
        self.slot_group(id, frame, label, e)
    }

    /// The slot's own element `e`, which carries its class, named as a group by the slot's
    /// `label`, granted or denied, so a screen reader names the content before reading it.
    /// No wrapper is added, so layout classes still place the slot itself.
    fn slot_group(
        &self,
        id: views_ir::NodeId,
        frame: &Frame,
        label: Option<String>,
        e: Div,
    ) -> AnyElement {
        match label {
            Some(label) => e
                .id(self.eid_as("slot", id, frame))
                .test_support()
                .role(Role::Group)
                .aria_label(label)
                .into_any_element(),
            None => e.into_any_element(),
        }
    }
}

/// The sentence a denied slot shows in its place: what it was for, when it has a label.
pub(crate) fn denied_notice(label: Option<&str>) -> String {
    match label {
        Some(l) => format!("{l} is not available here."),
        None => "This content is not available here.".to_string(),
    }
}
