// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Values the renderer checks at run time against a set only it knows, such as an icon name
//! an expression gives. A literal is checked by the validator before the view runs.

use views_expr::Value;
use views_ir::{Diagnostic, NodeId, Severity};

use crate::{Frame, Inst, Runtime};

/// The end of the key of a checked prop's warning: `name:value`, or `name:value@1.2` inside
/// a `For`, where each instance has its own.
const CHECKED: &str = ":value";

/// The key of the warning on `prop` for one instance.
fn checked_key(prop: &str, inst: &Inst) -> String {
    let at: Vec<String> = inst.0.iter().map(u64::to_string).collect();
    match at.is_empty() {
        true => format!("{prop}{CHECKED}"),
        false => format!("{prop}{CHECKED}@{}", at.join(".")),
    }
}

/// The instance a key made by [`checked_key`] is for; None for any other key.
pub(crate) fn checked_inst(key: &str) -> Option<Inst> {
    let (head, at) = match key.split_once('@') {
        Some((h, a)) => (h, Some(a)),
        None => (key, None),
    };
    let prop = head.strip_suffix(CHECKED)?;
    if prop.is_empty() || prop.contains(':') {
        return None;
    }
    match at {
        None => Some(Inst::default()),
        Some(at) => at
            .split('.')
            .map(|n| n.parse().ok())
            .collect::<Option<Vec<u64>>>()
            .map(Inst),
    }
}

impl Runtime {
    /// The text of `prop` on `id` in `frame`; None when it is missing or null. When the prop
    /// is an expression and `problem` finds its text wrong, giving a message and a hint, that
    /// is a `bad-value` warning on the node: one per loop instance, replaced as the value
    /// changes, and gone when the value is right again or is null. A warning that was not
    /// checked again before the renderer's next [`Runtime::keep_text_images`] goes then: its
    /// node or loop instance was not drawn (under an `If` that turned false, an item that
    /// left its `For`). A literal prop is never checked here: the validator reports it.
    pub fn checked_text(
        &self,
        id: NodeId,
        prop: &str,
        frame: &Frame,
        problem: impl FnOnce(&str) -> Option<(String, String)>,
    ) -> Option<String> {
        let value = self.eval(id, prop, frame);
        let text = match value {
            Value::Null => None,
            v => Some(v.to_text()),
        };
        let Some(node) = self.doc.nodes.get(&id) else {
            return text;
        };
        let key = (id, checked_key(prop, &frame.inst));
        self.checked_now.borrow_mut().insert(key.clone());
        let found = text
            .as_deref()
            .filter(|_| node.bindings.contains_key(prop))
            .and_then(problem);
        match found {
            Some((message, hint)) => {
                let d =
                    Diagnostic::new("bad-value", Severity::Warning, format!("{prop}: {message}"))
                        .on(node)
                        .hint(hint);
                self.errors.borrow_mut().insert(key, d);
            }
            None => {
                self.errors.borrow_mut().remove(&key);
            }
        }
        text
    }

    /// A problem the renderer found with what `id` draws in `frame`, such as a chart's
    /// records it cannot draw, under `about` (a prop name), as a message and a hint; or None
    /// when there is none now. Whether the values are written or computed, it is a
    /// `bad-value` warning on the node, kept like [`Runtime::checked_text`]'s: one per loop
    /// instance, gone when the problem is or when the node is no longer drawn.
    pub fn checked_found(
        &self,
        id: NodeId,
        about: &str,
        frame: &Frame,
        problem: Option<(String, String)>,
    ) {
        let Some(node) = self.doc.nodes.get(&id) else {
            return;
        };
        let key = (id, checked_key(about, &frame.inst));
        self.checked_now.borrow_mut().insert(key.clone());
        match problem {
            Some((message, hint)) => {
                let d = Diagnostic::new(
                    "bad-value",
                    Severity::Warning,
                    format!("{about}: {message}"),
                )
                .on(node)
                .hint(hint);
                self.errors.borrow_mut().insert(key, d);
            }
            None => {
                self.errors.borrow_mut().remove(&key);
            }
        }
    }

    /// Check the `min` and `max` of a numeric control as drawn in `frame`, each a finite
    /// number or None. When `min` is above `max` and at least one of them is computed, that
    /// is a `bad-value` warning on the node naming both; the control swaps them meanwhile.
    /// Bounds written as constants are left to the validator, which reports them before the
    /// view runs. Like [`Runtime::checked_text`], the warning is one per loop instance and
    /// goes when the bounds are in order again or the node is no longer drawn.
    pub fn checked_bounds(&self, id: NodeId, frame: &Frame, min: Option<f64>, max: Option<f64>) {
        let Some(node) = self.doc.nodes.get(&id) else {
            return;
        };
        // A key no prop has, so this warning never stands for a checked prop's.
        let key = (id, checked_key("bounds", &frame.inst));
        self.checked_now.borrow_mut().insert(key.clone());
        let computed = |prop: &str| {
            node.bindings.contains_key(prop)
                && self.parsed(id, prop).is_some_and(|p| !p.deps.is_empty())
        };
        let crossed = match (min, max) {
            (Some(lo), Some(hi)) if lo > hi && (computed("min") || computed("max")) => {
                Some((lo, hi))
            }
            _ => None,
        };
        match crossed {
            Some((lo, hi)) => {
                let msg = format!(
                    "max: min {} is above max {}",
                    views_expr::fmt_num(lo),
                    views_expr::fmt_num(hi)
                );
                let d = Diagnostic::new("bad-value", Severity::Warning, msg)
                    .on(node)
                    .hint("keep min at or below max; until then the control swaps them");
                self.errors.borrow_mut().insert(key, d);
            }
            None => {
                self.errors.borrow_mut().remove(&key);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_gives_back_its_instance() {
        for inst in [Inst::default(), Inst(vec![3]), Inst(vec![1, 20])] {
            assert_eq!(checked_inst(&checked_key("name", &inst)), Some(inst));
        }
        for other in [
            "name",
            "asset:image",
            "text:image@1",
            "name:value@x",
            ":value",
        ] {
            assert_eq!(checked_inst(other), None, "{other}");
        }
    }
}
