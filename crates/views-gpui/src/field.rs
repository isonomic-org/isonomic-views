// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What stands around a form field: its label with the mark of a required or an optional
//! field, under the label a line of help, and under the control, when the view says the value
//! is wrong, the error in place of the help. The label stands above the control, or beside it.

use std::collections::HashMap;

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled, TestSupportExt,
    component::{h_flex, v_flex},
    div,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::ViewPane;

/// The mark after the label of a required field.
const MARK: &str = "*";

/// The mark after the label of an optional field.
const OPTIONAL: &str = "(optional)";

/// What a field showed around its control in the last frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldNote {
    pub required: bool,
    pub error: Option<String>,
    pub description: Option<String>,
}

pub(crate) type FieldNotes = HashMap<NodeId, FieldNote>;

impl ViewPane {
    /// A prop as text, with nothing for a missing, null or blank value.
    fn words(&self, id: NodeId, prop: &str, frame: &Frame) -> Option<String> {
        self.s(id, prop, frame)
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
    }

    /// The error the view gives the field `id`, or else its form's, if any. The control is
    /// drawn as wrong with it.
    pub(crate) fn field_error(&self, id: NodeId, frame: &Frame) -> Option<String> {
        self.words(id, "error", frame)
            .or_else(|| self.form_error(id, frame))
    }

    /// Whether the control of field `id` is drawn with the invalid look: while it has an
    /// error. The answer is kept for [`Self::ringed`].
    pub(crate) fn invalid(&mut self, id: NodeId, frame: &Frame) -> bool {
        let bad = self.field_error(id, frame).is_some();
        if bad {
            self.rings.insert(id);
        }
        bad
    }

    /// `el`, the opener button of field `id`, inside the danger ring while it has an error.
    pub(crate) fn ringed_opener(
        &mut self,
        id: NodeId,
        frame: &Frame,
        el: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.invalid(id, frame) {
            crate::style::invalid_ring(el, cx)
        } else {
            el
        }
    }

    /// Whether the last frame drew the control of field `id` with the invalid look (the
    /// danger ring), in any instance.
    #[doc(hidden)]
    pub fn ringed(&self, id: NodeId) -> bool {
        self.rings.contains(&id)
    }

    /// Where the label of field `id` stands, from the `labels` of the nearest `Field` or
    /// `Form` that holds it (or of the `Field` itself): true for beside the control. A
    /// `Dialog`, `Sheet` or `Popover` between them ends the search, as it ends the form.
    fn label_beside(&self, id: NodeId, frame: &Frame) -> bool {
        let doc = self.rt.doc();
        let mut at = Some(id);
        while let Some(n) = at.and_then(|i| doc.node(i)) {
            if views_runtime::OWN_SCOPE.contains(&n.tag.as_str()) {
                return false;
            }
            if (n.is("Field") || n.is("Form")) && self.rt.has(n.id, "labels") {
                return match self.s(n.id, "labels", frame).as_deref() {
                    Some("beside") => true,
                    Some("auto") => views_catalog::BREAKPOINTS
                        .iter()
                        .find(|(name, _)| *name == "md")
                        .is_some_and(|(_, at)| self.width >= *at),
                    _ => false,
                };
            }
            at = n.parent;
        }
        false
    }

    /// The words assistive technology reads after the name of field `id`: its error, or
    /// else its help text.
    pub(crate) fn described(&self, id: NodeId, frame: &Frame) -> Option<String> {
        self.field_error(id, frame)
            .or_else(|| self.words(id, "description", frame))
    }

    /// Put the label with its required or optional mark, the help text under the label, or
    /// the error under the control in its place, around the control of field `id`. The label stands above
    /// the control, or beside it where the `labels` of its form or field say. A control with
    /// none of them is returned as it is.
    pub(crate) fn framed(
        &mut self,
        id: NodeId,
        frame: &Frame,
        control: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let note = FieldNote {
            required: self.flag(id, "required", frame),
            error: self.field_error(id, frame),
            description: self.words(id, "description", frame),
        };
        let optional = !note.required && self.flag(id, "optional", frame);
        // A checkbox or a switch draws its own label beside the box.
        let beside = self
            .rt
            .doc()
            .node(id)
            .is_some_and(|n| n.is("Checkbox") || n.is("Switch"));
        let label = self.words(id, "label", frame).filter(|_| !beside);
        if label.is_none() && note == FieldNote::default() && !optional {
            return control;
        }
        let t = crate::style::tokens(cx);
        let mark = || div().text_sm().text_color(t.danger).child(MARK);
        let optional_mark = || {
            div()
                .id(self.eid_as("field-mark", id, frame))
                .test_support()
                .text_sm()
                .text_color(t.muted_foreground)
                .child(OPTIONAL)
        };
        // The mark of a required checkbox or switch stands after its own label.
        let control = if beside && (note.required || optional) {
            let m = if note.required {
                mark().into_any_element()
            } else {
                optional_mark().into_any_element()
            };
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(control)
                .child(m)
                .into_any_element()
        } else {
            control
        };
        let mut head = v_flex().gap_1();
        if label.is_some() || ((note.required || optional) && !beside) {
            let mut line = div()
                .id(self.eid_as("field-label", id, frame))
                .test_support()
                .flex()
                .gap_1()
                .text_sm()
                .font_weight(ui::FontWeight::MEDIUM);
            if let Some(l) = label {
                line = line.child(l);
            }
            if note.required {
                line = line.child(mark());
            } else if optional {
                line = line.child(optional_mark());
            }
            head = head.child(line);
        }
        // An error takes the place of the help text: one line of either, not both.
        let help = note
            .description
            .as_ref()
            .filter(|_| note.error.is_none())
            .map(|d| {
                div()
                    .id(self.eid_as("field-help", id, frame))
                    .test_support()
                    .text_sm()
                    .text_color(t.muted_foreground)
                    .child(d.clone())
            });
        // The help stands under the label; a box or switch has its label beside it, so its
        // help stands under the box.
        let mut body = v_flex().gap_1p5().w_full().min_w_0();
        if beside {
            body = body.child(control).children(help);
        } else {
            head = head.children(help);
            body = body.child(control);
        }
        if let Some(e) = &note.error {
            body = body.child(div().text_sm().text_color(t.danger).child(e.clone()));
        }
        if frame.inst.0.is_empty() || !self.field_notes.contains_key(&id) {
            self.field_notes.insert(id, note);
        }
        if !beside && self.label_beside(id, frame) {
            return h_flex()
                .w_full()
                .gap_3()
                .items_start()
                .child(head.w(crate::style::label_width()).flex_none())
                .child(body)
                .into_any_element();
        }
        v_flex()
            .gap_1p5()
            .w_full()
            .child(head)
            .child(body)
            .into_any_element()
    }

    /// What the field `id` showed around its control in the last frame (first instance).
    #[doc(hidden)]
    pub fn field(&self, id: NodeId) -> Option<&FieldNote> {
        self.field_notes.get(&id)
    }
}
