// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The text limit on what is stored: a field's write through its `bind` and an action's
//! `set`, `append` or `toggle` never store a text longer than `max_text` bytes. A longer
//! text is cut to its first `max_text` bytes, on a character boundary, and the cut is a
//! `limit-text` warning on the node. Texts inside lists and records are held to it too.

use std::{collections::BTreeMap, sync::Arc};

use views_expr::Value;
use views_ir::{Diagnostic, NodeId, Severity};

use super::Frame;
use crate::Runtime;

/// The key of the warning a cut write through `bind` leaves on its node.
const BIND_CUT: &str = "bind:limit-text";

/// `s` cut to at most `max` bytes, on a character boundary.
pub fn cut_text(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut c = max;
    while !s.is_char_boundary(c) {
        c -= 1;
    }
    &s[..c]
}

/// `v` with every text in it held to `max` bytes; true when something was cut.
fn fit(v: Value, max: usize) -> (Value, bool) {
    match v {
        Value::Str(s) if s.len() > max => (Value::str(cut_text(&s, max)), true),
        Value::List(l) if l.iter().any(|v| too_long(v, max)) => {
            let items = l.iter().map(|v| fit(v.clone(), max).0).collect();
            (Value::list(items), true)
        }
        Value::Map(m) if m.values().any(|v| too_long(v, max)) => {
            let fields: BTreeMap<String, Value> = m
                .iter()
                .map(|(k, v)| (k.clone(), fit(v.clone(), max).0))
                .collect();
            (Value::Map(Arc::new(fields)), true)
        }
        v => (v, false),
    }
}

/// Whether `v` holds a text longer than `max` bytes anywhere.
fn too_long(v: &Value, max: usize) -> bool {
    match v {
        Value::Str(s) => s.len() > max,
        Value::List(l) => l.iter().any(|v| too_long(v, max)),
        Value::Map(m) => m.values().any(|v| too_long(v, max)),
        _ => false,
    }
}

impl Runtime {
    /// Two-way binding: write a new value through a node's `bind` prop. A text in it longer
    /// than the text limit is cut to the limit first, and a `limit-text` warning on the node
    /// says so until its next write that needs no cut.
    pub fn write_bind(&self, id: NodeId, frame: &Frame, value: Value) -> Result<(), String> {
        if self.read_only(id, frame) {
            return Err("this control is read-only".into());
        }
        let p = self.parsed(id, "bind").ok_or("this node has no bind")?;
        let e = p.expr.as_ref().map_err(|e| e.message.clone())?;
        let path = e
            .as_path()
            .ok_or("bind must name state, like shared.count")?;
        let path = self
            .resolve(&path, frame)
            .map_err(|e| e.unwrap_or_else(|| "bind must name local.* or shared.* state".into()))?;
        let (value, cut) = self.fit_text(value);
        self.text_was_cut(id, cut);
        self.set(&path, value)
    }

    /// `value` with every text in it held to the text limit, and whether something was cut.
    pub fn fit_text(&self, value: Value) -> (Value, bool) {
        fit(value, self.limits.max_text)
    }

    /// The text limit in bytes: the longest text a field shows or stores.
    pub fn max_text(&self) -> usize {
        self.limits.max_text
    }

    /// Put up, or take down, the warning that a write through the `bind` of `id` was cut.
    pub(crate) fn text_was_cut(&self, id: NodeId, cut: bool) {
        let key = (id, BIND_CUT.to_string());
        if !cut {
            self.errors.borrow_mut().remove(&key);
            return;
        }
        let mut d = Diagnostic::new("limit-text", Severity::Warning, self.cut_message("bind"));
        if let Some(n) = self.doc.nodes.get(&id) {
            d = d.on(n);
        }
        self.errors.borrow_mut().insert(key, d);
    }

    /// What a `limit-text` warning on `prop` says.
    pub(crate) fn cut_message(&self, prop: &str) -> String {
        format!(
            "{prop}: text longer than {} bytes is cut before it is stored",
            self.limits.max_text
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_cut_on_a_character_boundary() {
        assert_eq!(cut_text("abc", 3), "abc");
        assert_eq!(cut_text("abcd", 3), "abc");
        // "é" is two bytes: a cut inside it drops it whole.
        assert_eq!(cut_text("aé", 2), "a");
    }

    #[test]
    fn texts_inside_lists_and_records_are_cut() {
        let v = Value::list(vec![Value::str("abcd"), Value::Num(1.0)]);
        let (v, cut) = fit(v, 2);
        assert!(cut);
        assert_eq!(v, Value::list(vec![Value::str("ab"), Value::Num(1.0)]));
        let (same, cut) = fit(Value::str("ab"), 2);
        assert!(!cut);
        assert_eq!(same, Value::str("ab"));
    }
}
