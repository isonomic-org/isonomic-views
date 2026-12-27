// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The loop variables in scope at a point of the tree.

use std::collections::BTreeSet;

use views_expr::Value;

use super::{Inst, rows};

#[derive(Clone, Debug)]
pub(crate) struct Var {
    pub(crate) name: String,
    pub(crate) value: Value,
    /// The state path this variable stands for, when it is an item of a stored list.
    pub(crate) source: Option<Vec<String>>,
    /// Where the item was found, so a write can find it again after the list changed.
    pub(crate) row: Option<rows::Row>,
}

/// Loop variables in scope at a point of the tree.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub inst: Inst,
    pub(crate) vars: Vec<Var>,
    pub(crate) deps: BTreeSet<String>,
    /// Stored lists the frame's items come from: only a write to the list itself or above it
    /// (a new order, an item added or removed) reaches what is cached in this frame, not a
    /// write inside one item.
    pub(crate) shallow: BTreeSet<String>,
    /// The source of the loops the frame is inside (their list, names and key): a value
    /// cached in one loop's row is not used once the loop's source has changed.
    pub(crate) ctx: u64,
}

impl Frame {
    pub fn root() -> Frame {
        Frame::default()
    }

    pub fn var(&self, name: &str) -> Option<&Value> {
        self.vars
            .iter()
            .rev()
            .find(|v| v.name == name)
            .map(|v| &v.value)
    }

    /// The position of each stored row this frame stands in, outermost first.
    pub(crate) fn positions(&self) -> Vec<usize> {
        self.vars
            .iter()
            .filter_map(|v| v.row.as_ref().map(|r| r.index))
            .collect()
    }

    /// The item of the innermost `For` or the row of the innermost `Table` this frame is
    /// for, whatever name it goes by; nothing at the root.
    pub fn item(&self) -> Option<&Value> {
        let at = self.vars.len().checked_sub(2)?;
        self.vars.get(at).map(|v| &v.value)
    }
}
