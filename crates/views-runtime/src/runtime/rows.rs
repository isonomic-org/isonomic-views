// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which stored row a loop item stands for when a control writes through it. In a list with
//! a `key`, the row is found by its key at the time of the write, so a write lands on the
//! row the reader saw even when rows above it were added, removed or moved since.

use views_expr::Value;
use views_ir::NodeId;

use super::{Frame, Runtime, Var};

/// Where a loop item came from: its loop, the list path as the view writes it (`local.rows`,
/// `g.rows`), its position then, and its key with how many rows before it had the same key.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    pub(super) node: NodeId,
    pub(super) list: Vec<String>,
    pub(super) index: usize,
    pub(super) key: Option<(String, usize)>,
}

/// Why a path names no state to write: `None` when it is not state at all (a computed list's
/// item, the index, an unknown name), or what went wrong.
pub(crate) type Unresolved = Option<String>;

const GONE: &str = "the row this control stands for is no longer in the list; nothing was written";

impl Runtime {
    /// Turn a path written in the view into a state path: loop variables are replaced by the
    /// stored row they stand for, found again by its key when the loop has one.
    pub(crate) fn resolve(
        &self,
        path: &[String],
        frame: &Frame,
    ) -> Result<Vec<String>, Unresolved> {
        self.resolve_in(path, &frame.vars)
    }

    fn resolve_in(&self, path: &[String], vars: &[Var]) -> Result<Vec<String>, Unresolved> {
        let root = path.first().ok_or(None)?;
        // A loop variable shadows a scope of the same name, as it does when read.
        let Some(at) = vars.iter().rposition(|v| &v.name == root) else {
            let scope = matches!(root.as_str(), "local" | "saved" | "shared" | "data");
            return if scope { Ok(path.to_vec()) } else { Err(None) };
        };
        let mut p = self.row_path(vars, at)?;
        p.extend(path[1..].iter().cloned());
        Ok(p)
    }

    /// The state path of the item in `vars[at]` now.
    fn row_path(&self, vars: &[Var], at: usize) -> Result<Vec<String>, Unresolved> {
        let row = vars[at].row.as_ref().ok_or(None)?;
        let outer = &vars[..at];
        let mut list = self.resolve_in(&row.list, outer)?;
        let index = match &row.key {
            None => row.index,
            Some((key, nth)) => self.find_key(row, outer, &list, key, *nth)?,
        };
        list.push(index.to_string());
        Ok(list)
    }

    /// The position of the row with `key` (the `nth` of that key) in the list at `list`.
    fn find_key(
        &self,
        row: &Row,
        outer: &[Var],
        list: &[String],
        key: &str,
        nth: usize,
    ) -> Result<usize, Unresolved> {
        let items = self.get(list);
        let items = items.as_list().ok_or_else(|| Some(GONE.to_string()))?;
        let key_of = |i: usize| self.key_at(row, outer, &items[i], i);
        if row.index < items.len() && key_of(row.index).as_deref() == Some(key) {
            return Ok(row.index);
        }
        (0..items.len())
            .filter(|i| key_of(*i).as_deref() == Some(key))
            .nth(nth)
            .ok_or_else(|| Some(GONE.to_string()))
    }

    /// The key text loop `row.node` gives `item` at position `i`; None when the loop has left
    /// the document.
    fn key_at(&self, row: &Row, outer: &[Var], item: &Value, i: usize) -> Option<String> {
        let n = self.doc.nodes.get(&row.node)?;
        let mut f = Frame {
            vars: outer.to_vec(),
            ..Frame::default()
        };
        f.vars.push(Var {
            name: n.prop("as").unwrap_or(item_name(&n.tag)).to_string(),
            value: item.clone(),
            source: None,
            row: None,
        });
        f.vars.push(Var {
            name: n.prop("index").unwrap_or("index").to_string(),
            value: Value::Num(i as f64),
            source: None,
            row: None,
        });
        Some(self.eval_in(row.node, "key", &f).to_text())
    }

    /// The state path a path in the view stood for when the frame was made, through the
    /// stored rows of the loops around it; None when it names no stored state.
    pub(super) fn stored_path(&self, path: &[String], frame: &Frame) -> Option<Vec<String>> {
        let root = path.first()?;
        let Some(var) = frame.vars.iter().rev().find(|v| &v.name == root) else {
            let scope = matches!(root.as_str(), "local" | "saved" | "shared" | "data");
            return scope.then(|| path.to_vec());
        };
        let mut p = var.source.clone()?;
        p.extend(path[1..].iter().cloned());
        Some(p)
    }
}

/// The default item name of a loop: `row` in a `Table`, `item` in a `For`.
pub(super) fn item_name(tag: &str) -> &'static str {
    if tag == "Table" { "row" } else { "item" }
}
