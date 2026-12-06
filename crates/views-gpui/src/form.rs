// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Form`: a column of fields with one submit and one reset. The runtime checks and resets
//! the fields; the pane only remembers which form each field and button stands in.

use std::collections::HashMap;

use ui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, component::v_flex};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, pane::StateKey, style};

/// A form as the pane met it: its node and the frame it was drawn in.
pub(crate) type Met = (NodeId, Frame);

/// The form each field and button drawn in this frame stands in.
pub(crate) type FormOf = HashMap<StateKey, Met>;

impl ViewPane {
    pub(crate) fn form_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        class: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.forms.push((id, frame.clone()));
        let kids = self.kids(id, frame, window, cx);
        self.forms.pop();
        style::apply(v_flex().w_full().gap_3(), class, cx)
            .children(kids)
            .into_any_element()
    }

    /// Remember the form around the node being drawn, if there is one.
    pub(crate) fn in_form(&mut self, id: NodeId, frame: &Frame) {
        if let Some(form) = self.forms.last().cloned() {
            self.form_of.insert(self.key(id, frame), form);
        }
    }

    /// What a field that breaks a rule says once a submit of its form was stopped.
    pub(crate) fn form_error(&self, id: NodeId, frame: &Frame) -> Option<String> {
        let (form, at) = self.form_of.get(&self.key(id, frame))?;
        if !self.rt.form_stopped(*form, at) || self.flag(id, "disabled", frame) {
            return None;
        }
        self.rt.field_problem(id, frame).map(|p| p.text())
    }

    /// Submit the form around `id`. False when it stands in none.
    pub(crate) fn submit_form(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((form, at)) = self.form_of.get(&self.key(id, frame)).cloned() else {
            return false;
        };
        let effects = self.rt.submit(form, &at);
        self.took(effects);
        cx.notify();
        true
    }

    /// Reset the form around `id`. False when it stands in none.
    pub(crate) fn reset_form(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) -> bool {
        let Some((form, at)) = self.form_of.get(&self.key(id, frame)).cloned() else {
            return false;
        };
        let effects = self.rt.reset(form, &at);
        self.took(effects);
        cx.notify();
        true
    }

    /// Press the button `id` as the reader does (its first instance; for tests and hosts).
    pub fn press(&mut self, id: NodeId, cx: &mut Context<Self>) {
        self.pressed(id, &Frame::root(), cx);
    }

    /// A press on a button: its own actions, then what its `type` asks of the form.
    pub(crate) fn pressed(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) {
        self.fire(id, "onClick", frame, views_expr::Value::Null, cx);
        match self.s(id, "type", frame).as_deref() {
            Some("submit") => {
                self.submit_form(id, frame, cx);
            }
            Some("reset") => {
                self.reset_form(id, frame, cx);
            }
            _ => {}
        }
    }
}
