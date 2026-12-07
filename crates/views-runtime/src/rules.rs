// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rules a `Form` checks on its fields without a formula from the author: `required`,
//! `minLength` and `maxLength` on text, `min` and `max` on a number, and the shape of an
//! address in a `TextField` of type `email`. An empty field that is not required breaks no
//! rule.

use views_expr::{Value, fmt_num, is_email};
use views_ir::NodeId;

use crate::{Frame, Runtime};

/// What an empty required field says after a stopped submit.
pub const REQUIRED_TEXT: &str = "This field is required.";

/// The first rule a field breaks.
#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    /// Required, and it holds nothing.
    Required,
    /// Fewer characters than `minLength`.
    TooShort(usize),
    /// More characters than `maxLength`.
    TooLong(usize),
    /// A number under `min`.
    Below(f64),
    /// A number over `max`.
    Above(f64),
    /// A `TextField` of type `email` that holds no address.
    NotEmail,
}

impl Problem {
    /// The line shown under the field.
    pub fn text(&self) -> String {
        let chars = |n: &usize| if *n == 1 { "character" } else { "characters" };
        match self {
            Problem::Required => REQUIRED_TEXT.to_string(),
            Problem::TooShort(n) => format!("Use at least {n} {}.", chars(n)),
            Problem::TooLong(n) => format!("Use at most {n} {}.", chars(n)),
            Problem::Below(n) => format!("Enter {} or more.", fmt_num(*n)),
            Problem::Above(n) => format!("Enter {} or less.", fmt_num(*n)),
            Problem::NotEmail => "Enter an email address.".to_string(),
        }
    }
}

/// Whether a field of this tag holds nothing with the value `v`.
fn blank(tag: &str, v: &Value) -> bool {
    match (tag, v) {
        (_, Value::Null) => true,
        (_, Value::Str(s)) => s.trim().is_empty(),
        (_, Value::List(l)) => l.is_empty(),
        // A box that must be ticked, a switch that must be on.
        ("Checkbox" | "Switch", v) => !v.truthy(),
        // No star lit.
        ("Rating", Value::Num(n)) => n.is_nan() || *n <= 0.0,
        _ => false,
    }
}

impl Runtime {
    pub(crate) fn flag(&self, id: NodeId, prop: &str, frame: &Frame) -> bool {
        match self.eval(id, prop, frame) {
            Value::Str(s) => &*s == "true",
            v => v.truthy(),
        }
    }

    /// A number prop; nothing when it is missing or not a finite number.
    fn limit(&self, id: NodeId, prop: &str, frame: &Frame) -> Option<f64> {
        let n = match self.eval(id, prop, frame) {
            Value::Num(n) => n,
            Value::Str(s) => s.trim().parse().ok()?,
            _ => return None,
        };
        n.is_finite().then_some(n)
    }

    /// A length prop, in whole characters.
    fn length(&self, id: NodeId, prop: &str, frame: &Frame) -> Option<usize> {
        let n = self.limit(id, prop, frame)?;
        (n >= 0.0).then_some(n as usize)
    }

    /// Whether the field `id` is required and holds nothing.
    pub fn field_missing(&self, id: NodeId, frame: &Frame) -> bool {
        self.field_problem(id, frame) == Some(Problem::Required)
    }

    /// The first rule the field `id` breaks now, if any. The field's own `error` formula is
    /// not looked at here.
    pub fn field_problem(&self, id: NodeId, frame: &Frame) -> Option<Problem> {
        let tag = self.doc.node(id)?.tag.as_str();
        let value = self.eval(id, "bind", frame);
        if blank(tag, &value) {
            return self
                .flag(id, "required", frame)
                .then_some(Problem::Required);
        }
        match (tag, &value) {
            ("TextField" | "TextArea", Value::Str(s)) => {
                let len = s.chars().count();
                if let Some(min) = self.length(id, "minLength", frame).filter(|m| len < *m) {
                    return Some(Problem::TooShort(min));
                }
                if let Some(max) = self.length(id, "maxLength", frame).filter(|m| len > *m) {
                    return Some(Problem::TooLong(max));
                }
                let email =
                    tag == "TextField" && self.eval(id, "type", frame).as_str() == Some("email");
                (email && !is_email(s.trim())).then_some(Problem::NotEmail)
            }
            ("NumberInput", Value::Num(n)) => {
                if let Some(min) = self.limit(id, "min", frame).filter(|m| n < m) {
                    return Some(Problem::Below(min));
                }
                self.limit(id, "max", frame)
                    .filter(|m| n > m)
                    .map(Problem::Above)
            }
            _ => None,
        }
    }
}
