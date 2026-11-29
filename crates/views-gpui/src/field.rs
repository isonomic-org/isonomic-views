// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What stands around a form field: its label with the mark of a required field, and under
//! it a line of help or, when the view says the value is wrong, the error.

use std::collections::HashMap;

use ui::{AnyElement, Context, IntoElement, ParentElement, Styled, component::v_flex, div};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::ViewPane;

/// The mark after the label of a required field.
const MARK: &str = "*";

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

    /// Put the label, the required mark and the help or error text around the control of
    /// field `id`. A control with none of them is returned as it is.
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
        let label = self.words(id, "label", frame);
        if label.is_none() && note == FieldNote::default() {
            return control;
        }
        let t = crate::style::tokens(cx);
        let mut el = v_flex().gap_1p5().w_full();
        if label.is_some() || note.required {
            let mut head = div()
                .flex()
                .gap_1()
                .text_sm()
                .font_weight(ui::FontWeight::MEDIUM);
            if let Some(l) = label {
                head = head.child(l);
            }
            if note.required {
                head = head.child(div().text_color(t.danger).child(MARK));
            }
            el = el.child(head);
        }
        el = el.child(control);
        // An error takes the place of the help text: one line under a field, not two.
        if let Some(e) = &note.error {
            el = el.child(div().text_sm().text_color(t.danger).child(e.clone()));
        } else if let Some(d) = &note.description {
            el = el.child(
                div()
                    .text_sm()
                    .text_color(t.muted_foreground)
                    .child(d.clone()),
            );
        }
        if frame.inst.0.is_empty() || !self.field_notes.contains_key(&id) {
            self.field_notes.insert(id, note);
        }
        el.into_any_element()
    }

    /// What the field `id` showed around its control in the last frame (first instance).
    pub fn field(&self, id: NodeId) -> Option<&FieldNote> {
        self.field_notes.get(&id)
    }
}

/// What a `TextField` holds, from its `type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Text,
    Password,
    Email,
    Url,
    Tel,
    Search,
}

impl Kind {
    pub(crate) fn of(name: Option<&str>, multi: bool) -> Kind {
        match name {
            _ if multi => Kind::Text,
            Some("password") => Kind::Password,
            Some("email") => Kind::Email,
            Some("url") => Kind::Url,
            Some("tel") => Kind::Tel,
            Some("search") => Kind::Search,
            _ => Kind::Text,
        }
    }

    /// Whether the text is hidden as it is typed and kept out of what the pane reports.
    pub(crate) fn secret(self) -> bool {
        self == Kind::Password
    }

    /// Give the control what its kind asks for: what the platform should know it holds, the
    /// control that shows a password, the icon and the clear control of a search.
    pub(crate) fn dress(self, input: ui::component::input::Input) -> ui::component::input::Input {
        use ui::component::input::InputContentType as T;
        match self {
            Kind::Text => input,
            Kind::Password => input.content_type(T::Password).mask_toggle(),
            Kind::Email => input.content_type(T::EmailAddress),
            Kind::Url => input.content_type(T::Url),
            Kind::Tel => input.content_type(T::TelephoneNumber),
            Kind::Search => match crate::style::icon("search") {
                Some(icon) => input.prefix(ui::component::Icon::new(icon)).cleanable(true),
                None => input.cleanable(true),
            },
        }
    }
}
