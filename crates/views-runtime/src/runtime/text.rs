// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text content, and the items of `For` and the rows of `Table`.

use std::{
    collections::{HashMap, hash_map::DefaultHasher},
    hash::{Hash, Hasher},
};

use views_expr::{Expr, Value};
use views_ir::{Diagnostic, Kind, NodeId, Severity};

use super::{Frame, Runtime, Var};

impl Runtime {
    /// The plain text of a node: its text and `{expression}` children and those of the
    /// inline tags inside it, trimmed and bounded by the text limit.
    pub fn text(&self, id: NodeId, frame: &Frame) -> String {
        self.runs(id, frame).into_iter().map(|r| r.text).collect()
    }

    /// Like `text`, but keeps line breaks: common indentation is removed and blank lines at
    /// either end are dropped. For Markdown and Code.
    pub fn text_raw(&self, id: NodeId, frame: &Frame) -> String {
        let Some(n) = self.doc.nodes.get(&id) else {
            return String::new();
        };
        let mut out = String::new();
        for c in &n.children {
            match self.doc.nodes.get(c) {
                Some(cn) if cn.kind == Kind::Text => out.push_str(&cn.text),
                Some(cn) if cn.kind == Kind::Expr => {
                    out.push_str(&self.eval(*c, "value", frame).to_text())
                }
                _ => {}
            }
        }
        let lines: Vec<&str> = out.lines().collect();
        let first = lines
            .iter()
            .position(|l| !l.trim().is_empty())
            .unwrap_or(lines.len());
        let last = lines
            .iter()
            .rposition(|l| !l.trim().is_empty())
            .map_or(first, |i| i + 1);
        let body = &lines[first..last.max(first)];
        let indent = body
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.len() - l.trim_start().len())
            .min()
            .unwrap_or(0);
        body.iter()
            .map(|l| l.get(indent..).unwrap_or(l.trim_start()))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Frames for the items of a `For` node: `each`, `as` (default `item`), `index`
    /// (default `index`), optional `key`. At most `max_list` items.
    pub fn for_frames(&self, id: NodeId, frame: &Frame) -> Vec<Frame> {
        self.frames_over(id, "each", "item", frame).0
    }

    /// The frames of `for_frames`, and how many items the list holds when that is more than
    /// it shows (`max_list`); None when it shows them all. `each` is worked out once.
    pub fn for_items(&self, id: NodeId, frame: &Frame) -> (Vec<Frame>, Option<usize>) {
        let (frames, len) = self.frames_over(id, "each", "item", frame);
        (frames, (len > self.limits.max_list).then_some(len))
    }

    /// Frames for the rows of a `Table`, in the order of `rows`: each row as `row` (or the
    /// table's `as`) and its position in `rows` as `index`, keyed by `key` when given. A row
    /// keeps its frame, and the state of the components in its cells, when the table is
    /// sorted or paged.
    pub fn row_frames(&self, id: NodeId, frame: &Frame) -> Vec<Frame> {
        self.frames_over(id, "rows", "row", frame).0
    }

    /// Frames for the items of list prop `prop` of `id`: each item under the node's `as`
    /// name (default `item_name`) and its position under `index`, keyed by `key` when the
    /// node has one. At most `max_list` items; also the length of the whole list.
    pub(super) fn frames_over(
        &self,
        id: NodeId,
        prop: &str,
        item_name: &str,
        frame: &Frame,
    ) -> (Vec<Frame>, usize) {
        let list = self.eval(id, prop, frame);
        let items = match &list {
            Value::List(l) => l.clone(),
            _ => return (vec![], 0),
        };
        let Some(n) = self.doc.nodes.get(&id) else {
            return (vec![], items.len());
        };
        let item_name = n.prop("as").unwrap_or(item_name).to_string();
        let index_name = n.prop("index").unwrap_or("index").to_string();
        let source = self
            .parsed(id, prop)
            .and_then(|p| p.expr.as_ref().ok().and_then(Expr::as_path))
            .and_then(|p| self.resolve(&p, frame));
        let mut deps = frame.deps.clone();
        if let Some(p) = self.parsed(id, prop) {
            deps.extend(self.state_deps(&p.deps, frame));
        }
        if items.len() > self.limits.max_list {
            let d = Diagnostic::new(
                "limit-list",
                Severity::Warning,
                format!("only the first {} items are shown", self.limits.max_list),
            )
            .on(n);
            self.errors.borrow_mut().insert((id, prop.into()), d);
        }
        let mut seen: HashMap<String, usize> = HashMap::new();
        let frames = items
            .iter()
            .take(self.limits.max_list)
            .enumerate()
            .map(|(i, it)| {
                let mut f = Frame {
                    inst: frame.inst.clone(),
                    vars: frame.vars.clone(),
                    deps: deps.clone(),
                };
                f.vars.push(Var {
                    name: item_name.clone(),
                    value: it.clone(),
                    source: source.as_ref().map(|s| {
                        let mut p = s.clone();
                        p.push(i.to_string());
                        p
                    }),
                });
                f.vars.push(Var {
                    name: index_name.clone(),
                    value: Value::Num(i as f64),
                    source: None,
                });
                // A blank key counts as none, and a key seen before gets its count, so
                // every item has its own instance and keeps it while the rest move.
                let key = n
                    .has("key")
                    .then(|| self.eval_in(id, "key", &f).to_text())
                    .filter(|k| !k.trim().is_empty());
                let mut h = DefaultHasher::new();
                match key {
                    Some(k) => {
                        let count = seen.entry(k.clone()).or_default();
                        (id, "key", &k, *count).hash(&mut h);
                        *count += 1;
                    }
                    None => (id, i.to_string()).hash(&mut h),
                }
                f.inst.0.push(h.finish());
                f
            })
            .collect();
        (frames, items.len())
    }
}
