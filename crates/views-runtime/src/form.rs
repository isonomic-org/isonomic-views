// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Form`: one submit and one reset for a group of fields.
//!
//! A submit first looks at every field the form shows, through `If`, `Else` and `For`. A
//! field that breaks a rule (see `rules.rs`), or whose `error` is not empty, stops it, and
//! the form remembers that it was stopped so that those fields can say what is wrong. A
//! submit that goes through gives `onSubmit` the fields' values as `event`, and while a
//! request it started waits for its answer the form is pending and takes no other submit.
//! A reset puts the fields bound to `local` state back to what the view declared, and with
//! `resetShared` also those bound to `shared` state.

use std::collections::{BTreeMap, HashMap};

use views_expr::Value;
use views_ir::{Kind, NodeId};

use crate::{Chain, Effect, Frame, Inst, Runtime};

/// Original field names, kept as a fixed array for callers that rely on its type.
/// Use [`is_form_field`] to include controls added since 1.1.
pub const FORM_FIELDS: [&str; 17] = [
    "TextField",
    "TextArea",
    "NumberInput",
    "Select",
    "Combobox",
    "DatePicker",
    "TimePicker",
    "MonthPicker",
    "TagInput",
    "ColorPicker",
    "CodeInput",
    "RadioGroup",
    "SegmentedControl",
    "Rating",
    "Slider",
    "Checkbox",
    "Switch",
];

/// Whether a form checks and resets a component with this tag.
pub fn is_form_field(tag: &str) -> bool {
    matches!(tag, "FileInput" | "CheckboxGroup") || FORM_FIELDS.contains(&tag)
}

/// The forms whose last submit was stopped, each with what stopped it.
pub(crate) type Stopped = HashMap<(NodeId, Inst), Stop>;

/// What stopped a submit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Stop {
    /// A field that breaks a rule or carries an error.
    Field,
    /// More fields than [`MAX_FORM_FIELDS`].
    TooManyFields,
}

/// Fields of one form by default (`Limits::max_form_fields`); a longer form is not submitted.
pub const MAX_FORM_FIELDS: usize = 500;

/// What a form of more than [`MAX_FORM_FIELDS`] fields says after a stopped submit.
pub const TOO_MANY_FIELDS_TEXT: &str = "This form has too many fields, so it cannot be submitted.";

/// The value the view declared at `path`, or nothing when the path runs through a list item
/// the declaration does not have (a row added later). A record without the key declares null.
pub(crate) fn declared(init: &Value, path: &[String]) -> Option<Value> {
    let mut cur = init.clone();
    for seg in path {
        if let Value::List(l) = &cur {
            let i = seg.parse::<usize>().ok()?;
            if i >= l.len() {
                return None;
            }
        }
        cur = cur.at_path(&[seg]);
    }
    Some(cur)
}

/// Whether an `error` formula gave nothing.
pub(crate) fn blank(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Str(s) => s.trim().is_empty(),
        _ => false,
    }
}

impl Runtime {
    /// The fields the form `form` shows now, in document order, each with its frame.
    pub fn form_fields(&self, form: NodeId, frame: &Frame) -> Vec<(NodeId, Frame)> {
        let mut out = Vec::new();
        if let Some(n) = self.doc.node(form) {
            self.collect_fields(&n.children, frame, &mut out);
        }
        out
    }

    fn collect_fields(&self, ids: &[NodeId], frame: &Frame, out: &mut Vec<(NodeId, Frame)>) {
        let mut chain = Chain::default();
        for &id in ids {
            if out.len() > self.limits.max_form_fields {
                return;
            }
            let Some(n) = self.doc.node(id) else {
                continue;
            };
            if n.kind != Kind::Element {
                continue;
            }
            if let Some(shown) = self.branch(id, frame, &mut chain) {
                if shown {
                    self.collect_fields(&n.children, frame, out);
                }
                continue;
            }
            match n.tag.as_str() {
                "For" => {
                    for f in self.for_frames(id, frame) {
                        self.collect_fields(&n.children, &f, out);
                    }
                }
                // A form inside a form is its own group; a closed dialog shows nothing.
                "Form" | "Dialog" | "Sheet" | "Popover" | "Menu" => {}
                t if is_form_field(t) => out.push((id, frame.clone())),
                // A `Field` stops a submit by its own `error`; what is inside is checked too.
                "Field" => {
                    out.push((id, frame.clone()));
                    self.collect_fields(&n.children, frame, out);
                }
                _ => self.collect_fields(&n.children, frame, out),
            }
        }
    }

    /// Whether the last submit of the form was stopped: by a field that breaks a rule or
    /// carries an error, or because the form has more than [`MAX_FORM_FIELDS`] fields.
    /// [`Runtime::form_note`] tells the two apart.
    pub fn form_stopped(&self, form: NodeId, frame: &Frame) -> bool {
        self.stopped
            .borrow()
            .contains_key(&(form, frame.inst.clone()))
    }

    /// What the form itself says after a stopped submit: the reason when it was not one of
    /// its fields. Nothing otherwise.
    pub fn form_note(&self, form: NodeId, frame: &Frame) -> Option<&'static str> {
        match self.stopped.borrow().get(&(form, frame.inst.clone())) {
            Some(Stop::TooManyFields) => Some(TOO_MANY_FIELDS_TEXT),
            _ => None,
        }
    }

    /// The fields that stop a submit of the form now. Disabled fields are not looked at.
    pub fn form_problems(&self, form: NodeId, frame: &Frame) -> Vec<NodeId> {
        self.form_fields(form, frame)
            .into_iter()
            .filter(|(id, f)| self.stops(*id, f))
            .map(|(id, _)| id)
            .collect()
    }

    /// The first field in document order that stops a submit of the form now, with its
    /// frame: the one a stopped submit puts the focus in.
    pub fn form_first_problem(&self, form: NodeId, frame: &Frame) -> Option<(NodeId, Frame)> {
        self.form_fields(form, frame)
            .into_iter()
            .find(|(id, f)| self.stops(*id, f))
    }

    /// Whether the field `id` stops a submit: it is not disabled, and it breaks a rule or
    /// carries an error.
    pub(crate) fn stops(&self, id: NodeId, f: &Frame) -> bool {
        !self.flag(id, "disabled", f)
            && (self.field_problem(id, f).is_some() || !blank(&self.eval(id, "error", f)))
    }

    /// The state path the field `id` is bound to, if its `bind` is a path.
    pub(crate) fn bound_path(&self, id: NodeId, frame: &Frame) -> Option<Vec<String>> {
        self.parsed(id, "bind")
            .and_then(|p| p.expr.as_ref().ok().and_then(views_expr::Expr::as_path))
            .and_then(|p| self.resolve(&p, frame).ok())
    }

    /// The values of the form's fields as one record, each under the last part of the path
    /// its field is bound to (`local.email` gives `email`). When two fields end in the same
    /// name the first keeps it. Disabled fields are left out.
    pub fn form_values(&self, form: NodeId, frame: &Frame) -> Value {
        let mut out = BTreeMap::new();
        for (id, f) in self.form_fields(form, frame) {
            if self.flag(id, "disabled", &f) {
                continue;
            }
            if let Some(name) = self.bound_path(id, &f).and_then(|p| p.last().cloned()) {
                out.entry(name).or_insert_with(|| self.eval(id, "bind", &f));
            }
        }
        Value::map(out)
    }

    /// Whether a request that the form's `onSubmit` started still waits for its answer.
    /// While it does, the form takes no other submit and its submit buttons are busy.
    pub fn form_pending(&self, form: NodeId, frame: &Frame) -> bool {
        self.requests
            .borrow()
            .waiting
            .iter()
            .any(|w| w.id == Some(form) && w.prop == "onSubmit" && w.frame.inst == frame.inst)
    }

    /// Submit the form: run its `onSubmit`, with the fields' values
    /// ([`Runtime::form_values`]) as `event`, unless a field stops it or it has more than
    /// [`MAX_FORM_FIELDS`] fields. Returns no effects when it was stopped;
    /// [`Runtime::form_stopped`] then says so, and [`Runtime::form_note`] gives the reason
    /// when it was not a field. While the form is pending ([`Runtime::form_pending`]), or
    /// disabled, a submit does nothing.
    pub fn submit(&self, form: NodeId, frame: &Frame) -> Vec<Effect> {
        if self.form_pending(form, frame) || self.disabled(form, frame) {
            return vec![];
        }
        let key = (form, frame.inst.clone());
        let stop = if self.form_fields(form, frame).len() > self.limits.max_form_fields {
            Some(Stop::TooManyFields)
        } else if !self.form_problems(form, frame).is_empty() {
            Some(Stop::Field)
        } else {
            None
        };
        if let Some(stop) = stop {
            self.stopped.borrow_mut().insert(key, stop);
            return vec![];
        }
        self.stopped.borrow_mut().remove(&key);
        let values = self.form_values(form, frame);
        self.dispatch(form, "onSubmit", frame, values)
    }

    /// Reset the form: every field bound to `local` state goes back to the value the view
    /// declared for it, the form is no longer stopped, and its `onReset` runs. A field of a
    /// list row the view did not declare (one added later) keeps what it holds. A field
    /// bound to `shared` state keeps what it holds unless the form has `resetShared`; then
    /// it goes back to what the view declared, a write the store may refuse like any other.
    /// A read-only or disabled field is reset too. A disabled form does nothing.
    pub fn reset(&self, form: NodeId, frame: &Frame) -> Vec<Effect> {
        if self.disabled(form, frame) {
            return vec![];
        }
        let shared = self.flag(form, "resetShared", frame);
        for (id, f) in self.form_fields(form, frame) {
            let Some(path) = self.bound_path(id, &f) else {
                continue;
            };
            let first = match path.first().map(String::as_str) {
                Some("local") => declared(&self.local_init.borrow(), &path[1..]),
                Some("shared") if shared => declared(&self.shared_init.borrow(), &path[1..]),
                _ => None,
            };
            if let Some(first) = first {
                let _ = self.set(&path, first);
            }
        }
        self.stopped
            .borrow_mut()
            .remove(&(form, frame.inst.clone()));
        self.dispatch(form, "onReset", frame, Value::Null)
    }
}
