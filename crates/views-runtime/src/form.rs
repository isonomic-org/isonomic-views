// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Form`: one submit and one reset for a group of fields.
//!
//! A submit first looks at every field the form shows, through `If` and `For`. A `required`
//! field that is empty, or a field whose `error` is not empty, stops it, and the form
//! remembers that it was stopped so that the empty required fields can say so. A reset puts
//! the fields bound to `local` state back to what the view declared.

use std::collections::HashSet;

use views_expr::Value;
use views_ir::{Kind, NodeId};

use crate::{Effect, Frame, Inst, Runtime};

/// The components a form checks and resets.
pub const FORM_FIELDS: [&str; 6] = [
    "TextField",
    "TextArea",
    "NumberInput",
    "Select",
    "RadioGroup",
    "DatePicker",
];

/// What an empty required field says after a stopped submit.
pub const REQUIRED_TEXT: &str = "This field is required.";

/// The forms whose last submit was stopped.
pub(crate) type Stopped = HashSet<(NodeId, Inst)>;

/// At most this many fields of one form are checked; a longer form is not submitted.
pub const MAX_FORM_FIELDS: usize = 500;

fn blank(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Str(s) => s.trim().is_empty(),
        Value::List(l) => l.is_empty(),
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
        for &id in ids {
            if out.len() > MAX_FORM_FIELDS {
                return;
            }
            let Some(n) = self.doc.node(id) else {
                continue;
            };
            if n.kind != Kind::Element {
                continue;
            }
            match n.tag.as_str() {
                "If" => {
                    if self.eval(id, "when", frame).truthy() {
                        self.collect_fields(&n.children, frame, out);
                    }
                }
                "For" => {
                    for f in self.for_frames(id, frame) {
                        self.collect_fields(&n.children, &f, out);
                    }
                }
                // A form inside a form is its own group; a closed dialog shows nothing.
                "Form" | "Dialog" | "Popover" | "Menu" => {}
                t if FORM_FIELDS.contains(&t) => out.push((id, frame.clone())),
                _ => self.collect_fields(&n.children, frame, out),
            }
        }
    }

    fn flag(&self, id: NodeId, prop: &str, frame: &Frame) -> bool {
        match self.eval(id, prop, frame) {
            Value::Str(s) => &*s == "true",
            v => v.truthy(),
        }
    }

    /// Whether the field `id` is required and holds nothing.
    pub fn field_missing(&self, id: NodeId, frame: &Frame) -> bool {
        self.flag(id, "required", frame) && blank(&self.eval(id, "bind", frame))
    }

    /// Whether the last submit of the form was stopped by a field.
    pub fn form_stopped(&self, form: NodeId, frame: &Frame) -> bool {
        self.stopped.borrow().contains(&(form, frame.inst.clone()))
    }

    /// The fields that stop a submit of the form now. Disabled fields are not looked at.
    pub fn form_problems(&self, form: NodeId, frame: &Frame) -> Vec<NodeId> {
        self.form_fields(form, frame)
            .into_iter()
            .filter(|(id, f)| {
                !self.flag(*id, "disabled", f)
                    && (self.field_missing(*id, f) || !blank(&self.eval(*id, "error", f)))
            })
            .map(|(id, _)| id)
            .collect()
    }

    /// Submit the form: run its `onSubmit` unless a field stops it. Returns no effects when
    /// it was stopped; [`Runtime::form_stopped`] then says so.
    pub fn submit(&self, form: NodeId, frame: &Frame) -> Vec<Effect> {
        let key = (form, frame.inst.clone());
        let fields = self.form_fields(form, frame).len();
        if fields > MAX_FORM_FIELDS || !self.form_problems(form, frame).is_empty() {
            self.stopped.borrow_mut().insert(key);
            return vec![];
        }
        self.stopped.borrow_mut().remove(&key);
        self.dispatch(form, "onSubmit", frame, Value::Null)
    }

    /// Reset the form: every field bound to `local` state goes back to the value the view
    /// declared for it, the form is no longer stopped, and its `onReset` runs.
    pub fn reset(&self, form: NodeId, frame: &Frame) -> Vec<Effect> {
        for (id, f) in self.form_fields(form, frame) {
            let path = self
                .parsed(id, "bind")
                .and_then(|p| p.expr.as_ref().ok().and_then(views_expr::Expr::as_path))
                .and_then(|p| self.resolve(&p, &f));
            if let Some(path) = path.filter(|p| p.first().is_some_and(|r| r == "local")) {
                let first = self.local_init.borrow().at_path(&path[1..]);
                let _ = self.set(&path, first);
            }
        }
        self.stopped
            .borrow_mut()
            .remove(&(form, frame.inst.clone()));
        self.dispatch(form, "onReset", frame, Value::Null)
    }
}
