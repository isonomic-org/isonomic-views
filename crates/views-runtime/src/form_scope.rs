// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `form`: what a formula inside a `Form` reads of that form now.
//!
//! - `form.valid`: no field the form shows breaks a rule or carries an error (what a submit
//!   would check now, whether or not one was tried), and it has no more than
//!   [`MAX_FORM_FIELDS`] fields.
//! - `form.dirty`: a field bound to state holds something other than what the view declared
//!   there.
//! - `form.errors`: the line of each field that would stop a submit, in document order: its
//!   own `error`, or else what its first broken rule says.
//!
//! It is worked out each time it is read, never cached. A formula that this work itself
//! reads (a field's `error` that reads `form`) gets null for `form`.

use views_expr::Value;
use views_ir::NodeId;

use crate::{
    Frame, Runtime,
    form::{MAX_FORM_FIELDS, blank, declared},
};

/// The name a formula inside a form reads it by.
pub(crate) const FORM: &str = "form";

impl Runtime {
    /// The `form` record for the formula of the node now being worked out: nothing outside a
    /// form, null while a `form` record is already being worked out.
    pub(crate) fn form_scope(&self, frame: &Frame) -> Option<Value> {
        let at = self.at.get()?;
        let form = self.doc.ancestors(at).find(|n| n.is("Form"))?.id;
        if self.in_form_scope.replace(true) {
            return Some(Value::Null);
        }
        let v = self.form_record(form, frame);
        self.in_form_scope.set(false);
        Some(v)
    }

    /// `valid`, `dirty` and `errors` of the form `form`, as [`FORM`] gives them.
    pub(crate) fn form_record(&self, form: NodeId, frame: &Frame) -> Value {
        let fields = self.form_fields(form, frame);
        let mut errors = Vec::new();
        let mut dirty = false;
        for (id, f) in &fields {
            if self.stops(*id, f) {
                let own = self.eval(*id, "error", f);
                let line = if blank(&own) {
                    self.field_line(*id, f).unwrap_or_default()
                } else {
                    own.to_text()
                };
                errors.push(Value::str(line.trim()));
            }
            dirty = dirty || self.field_dirty(*id, f);
        }
        let valid = errors.is_empty() && fields.len() <= MAX_FORM_FIELDS;
        Value::map(
            [
                ("valid".to_string(), Value::Bool(valid)),
                ("dirty".to_string(), Value::Bool(dirty)),
                ("errors".to_string(), Value::list(errors)),
            ]
            .into_iter()
            .collect(),
        )
    }

    /// Whether the field `id` holds something other than what the view declared at the path
    /// it is bound to. A field of a row the view did not declare, or bound to no state, is not.
    fn field_dirty(&self, id: NodeId, frame: &Frame) -> bool {
        let Some(path) = self.bound_path(id, frame) else {
            return false;
        };
        let first = match path.first().map(String::as_str) {
            Some("local") => declared(&self.local_init.borrow(), &path[1..]),
            Some("shared") => declared(&self.shared_init.borrow(), &path[1..]),
            _ => None,
        };
        first.is_some_and(|first| first != self.eval(id, "bind", frame))
    }
}

/// Whether a formula with these names reads the `form` of the form around it, not a loop
/// variable of that name.
pub(crate) fn reads_form(deps: &std::collections::BTreeSet<String>, frame: &crate::Frame) -> bool {
    frame.var(FORM).is_none() && deps.iter().any(|d| d.split('.').next() == Some(FORM))
}
