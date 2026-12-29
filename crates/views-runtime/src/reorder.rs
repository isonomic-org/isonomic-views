// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Moving an item of a `For reorder` list to a new place: the new order is written through
//! the list's `each`, which must name `local` or `shared` state.

use std::{collections::BTreeMap, sync::Arc};

use views_expr::Value;
use views_ir::{Diagnostic, NodeId, Severity};

use crate::{Frame, Runtime};

/// The event `onReorder` runs with: the item that moved, and its place before and after.
pub fn reorder_event(item: Value, from: usize, to: usize) -> Value {
    let mut m = BTreeMap::new();
    m.insert("item".to_string(), item);
    m.insert("from".to_string(), Value::Num(from as f64));
    m.insert("to".to_string(), Value::Num(to as f64));
    Value::Map(Arc::new(m))
}

/// The list `list` with the item at `from` moved to `to`. A place past the end is the end.
pub fn moved(list: &[Value], from: usize, to: usize) -> Vec<Value> {
    let mut l = list.to_vec();
    if from >= l.len() {
        return l;
    }
    let item = l.remove(from);
    l.insert(to.min(l.len()), item);
    l
}

impl Runtime {
    /// Move `item` of the `For` `id`, which was at place `from`, to place `to`. When the list
    /// still has `item` at `from` that one moves, so of equal items the one dragged moves;
    /// otherwise it is found by its value in the list as it is now, so a list that changed
    /// while the reader dragged moves the right item or none.
    /// Returns the places it moved from and to; None when nothing moved (the item is gone,
    /// or dropped on its own place, or the list stands in a disabled group). Errors when
    /// `each` names no state.
    pub fn reorder(
        &self,
        id: NodeId,
        frame: &Frame,
        item: &Value,
        from: usize,
        to: usize,
    ) -> Result<Option<(usize, usize)>, String> {
        if self.disabled(id, frame) {
            return Ok(None);
        }
        let Value::List(list) = self.eval(id, "each", frame) else {
            return Ok(None);
        };
        let Some(from) = (list.get(from) == Some(item))
            .then_some(from)
            .or_else(|| list.iter().position(|v| v == item))
        else {
            return Ok(None);
        };
        let to = to.min(list.len().saturating_sub(1));
        if from == to {
            return Ok(None);
        }
        let p = self.parsed(id, "each").ok_or("this node has no each")?;
        let e = p.expr.as_ref().map_err(|e| e.message.clone())?;
        let path = e
            .as_path()
            .ok_or("reorder needs each to name state, like local.items")?;
        let path = self.resolve(&path, frame).map_err(|e| {
            e.unwrap_or_else(|| "reorder needs each to name local.* or shared.* state".into())
        })?;
        let new = moved(&list, from, to);
        self.set(&path, Value::List(Arc::new(new)))?;
        self.errors.borrow_mut().remove(&(id, REORDER.to_string()));
        Ok(Some((from, to)))
    }

    /// Put up the warning that a move in the `For` `id` could not be written, saying why.
    pub fn reorder_failed(&self, id: NodeId, why: &str) {
        let mut d = Diagnostic::new("bad-bind", Severity::Warning, format!("reorder: {why}"));
        if let Some(n) = self.doc.nodes.get(&id) {
            d = d.on(n);
        }
        self.errors
            .borrow_mut()
            .insert((id, REORDER.to_string()), d);
    }
}

/// The key a failed move's warning is kept under.
const REORDER: &str = "reorder";

#[cfg(test)]
mod tests {
    use super::*;

    fn nums(v: &[f64]) -> Vec<Value> {
        v.iter().map(|n| Value::Num(*n)).collect()
    }

    #[test]
    fn an_item_moves_down_and_up_and_past_the_end_is_the_end() {
        let l = nums(&[1., 2., 3., 4.]);
        assert_eq!(moved(&l, 0, 2), nums(&[2., 3., 1., 4.]));
        assert_eq!(moved(&l, 3, 0), nums(&[4., 1., 2., 3.]));
        assert_eq!(moved(&l, 1, 99), nums(&[1., 3., 4., 2.]));
        assert_eq!(
            moved(&l, 9, 0),
            l,
            "a place that is not there moves nothing"
        );
    }
}
