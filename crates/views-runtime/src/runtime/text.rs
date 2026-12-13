// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text content, and the items of `For` and `List` and the rows of `Table`.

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

    /// The frames of `row_frames`, and how many rows `rows` holds when that is more than the
    /// table shows (`max_list`); None when it shows them all.
    pub fn row_items(&self, id: NodeId, frame: &Frame) -> (Vec<Frame>, Option<usize>) {
        let (frames, len) = self.frames_over(id, "rows", "row", frame);
        (frames, (len > self.limits.max_list).then_some(len))
    }

    /// Frames for the items of a `List` whose children draw them: each item as `item` and its position
    /// as `index`, in the order of `items`, at most `max_list` of them. A `key` on the List
    /// names the List among its siblings, so it does not key the items.
    pub fn list_frames(&self, id: NodeId, frame: &Frame) -> Vec<Frame> {
        self.frames_over(id, "items", "item", frame).0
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
            _ => Default::default(),
        };
        let Some(n) = self.doc.nodes.get(&id) else {
            return (vec![], items.len());
        };
        // A list that is not there yet (null) is no rows, without a word; a record, a number
        // or a text is a mistake the author should see.
        if !matches!(list, Value::List(_) | Value::Null) {
            let d = Diagnostic::new(
                "bad-value",
                Severity::Warning,
                format!(
                    "{prop}: a {} is not a list; nothing is repeated",
                    list.type_name()
                ),
            )
            .on(n)
            .hint(NOT_A_LIST);
            self.errors.borrow_mut().insert((id, prop.into()), d);
        }
        // A list made past the list limit fails to evaluate; a table's says how to page.
        if prop == "rows"
            && let Some(d) = self.errors.borrow_mut().get_mut(&(id, prop.into()))
            && d.code == "expr-eval"
            && d.message.contains("list limit")
        {
            d.hint = Some(PAGE_ROWS.into());
        }
        let item_name = n.prop("as").unwrap_or(item_name).to_string();
        let index_name = n.prop("index").unwrap_or("index").to_string();
        let written = self
            .parsed(id, prop)
            .and_then(|p| p.expr.as_ref().ok().and_then(Expr::as_path));
        let source = written.as_ref().and_then(|p| self.stored_path(p, frame));
        // The items of a stored list are read through their own paths, so a frame depends
        // only on the list's order and length; the items of a computed list are copies, so
        // a frame depends on everything the list was computed from.
        let mut deps = frame.deps.clone();
        let mut shallow = frame.shallow.clone();
        match &source {
            Some(s) => {
                shallow.insert(s.join("."));
            }
            None => {
                if let Some(p) = self.parsed(id, prop) {
                    deps.extend(self.state_deps(&p.deps, frame));
                }
            }
        }
        if items.len() > self.limits.max_list {
            let (what, hint) = match prop {
                "rows" => ("rows", Some(PAGE_ROWS)),
                _ => ("items", None),
            };
            let mut d = Diagnostic::new(
                "limit-list",
                Severity::Warning,
                format!("only the first {} {what} are shown", self.limits.max_list),
            )
            .on(n);
            d.hint = hint.map(str::to_string);
            self.errors.borrow_mut().insert((id, prop.into()), d);
        }
        let ctx = {
            let mut h = DefaultHasher::new();
            let source = |name: &str| (n.bindings.get(name), n.props.get(name));
            (
                frame.ctx,
                id,
                source(prop),
                source("key"),
                &item_name,
                &index_name,
            )
                .hash(&mut h);
            h.finish()
        };
        let mut seen: HashMap<String, usize> = HashMap::new();
        let frames: Vec<Frame> = items
            .iter()
            .take(self.limits.max_list)
            .enumerate()
            .map(|(i, it)| {
                let mut f = Frame {
                    inst: frame.inst.clone(),
                    vars: frame.vars.clone(),
                    deps: deps.clone(),
                    shallow: shallow.clone(),
                    ctx,
                };
                f.vars.push(Var {
                    name: item_name.clone(),
                    value: it.clone(),
                    source: source.as_ref().map(|s| {
                        let mut p = s.clone();
                        p.push(i.to_string());
                        p
                    }),
                    row: None,
                });
                f.vars.push(Var {
                    name: index_name.clone(),
                    value: Value::Num(i as f64),
                    source: None,
                    row: None,
                });
                // A blank key counts as none, and a key seen before gets its count, so
                // every item has its own instance and keeps it while the rest move.
                let key = (n.has("key") && !n.is("List"))
                    .then(|| self.eval_in(id, "key", &f).to_text())
                    .filter(|k| !k.trim().is_empty());
                let mut h = DefaultHasher::new();
                let key = key.map(|k| {
                    let count = seen.entry(k.clone()).or_default();
                    (id, "key", &k, *count).hash(&mut h);
                    *count += 1;
                    (k, *count - 1)
                });
                if key.is_none() {
                    (id, i.to_string()).hash(&mut h);
                }
                f.inst.0.push(h.finish());
                if source.is_some() {
                    let at = f.vars.len() - 2;
                    f.vars[at].row = Some(super::rows::Row {
                        node: id,
                        list: written.clone().unwrap_or_default(),
                        index: i,
                        key,
                    });
                }
                f
            })
            .collect();
        self.note_duplicate_keys(n, &seen, frame);
        self.forget_gone_rows(id, frame, &frames);
        (frames, items.len())
    }

    /// One `duplicate-key` warning on a loop whose `key` gives the same text to two rows.
    /// The rows still keep their own values and instances. Inside another loop each row of
    /// the outer loop counts on its own: the warning stays while any of them repeats a key.
    fn note_duplicate_keys(
        &self,
        n: &views_ir::Node,
        seen: &HashMap<String, usize>,
        frame: &Frame,
    ) {
        let repeated = seen
            .iter()
            .filter(|(_, c)| **c > 1)
            .map(|(k, _)| k)
            .min()
            .cloned();
        {
            let mut dups = self.dup_keys.borrow_mut();
            let per = dups.entry(n.id).or_default();
            match repeated {
                Some(k) => {
                    per.insert(frame.inst.clone(), k);
                }
                None => {
                    per.remove(&frame.inst);
                }
            }
        }
        self.show_duplicate_key(n.id);
    }

    /// After the rows of loop `outer` in `frame` are built: forget what loops inside it noted
    /// for rows that are no longer in the list.
    fn forget_gone_rows(&self, outer: NodeId, frame: &Frame, rows: &[Frame]) {
        let depth = frame.inst.0.len();
        let inner: Vec<NodeId> = self
            .dup_keys
            .borrow()
            .iter()
            .filter(|(_, per)| !per.is_empty())
            .map(|(id, _)| *id)
            .filter(|id| *id != outer && self.doc.ancestors(*id).any(|a| a.id == outer))
            .collect();
        for id in inner {
            if let Some(per) = self.dup_keys.borrow_mut().get_mut(&id) {
                per.retain(|inst, _| {
                    inst.0.len() <= depth
                        || inst.0[..depth] != frame.inst.0[..]
                        || rows.iter().any(|r| inst.0.starts_with(&r.inst.0))
                });
            }
            self.show_duplicate_key(id);
        }
    }

    /// Set or clear the `duplicate-key` warning of loop `id` from what its instances noted.
    fn show_duplicate_key(&self, id: NodeId) {
        let err_key = (id, "duplicate-key".to_string());
        let first = self
            .dup_keys
            .borrow()
            .get(&id)
            .and_then(|per| per.values().min().cloned());
        match (first, self.doc.nodes.get(&id)) {
            (Some(k), Some(n)) => {
                let d = Diagnostic::new(
                    "duplicate-key",
                    Severity::Warning,
                    format!("key \"{k}\" is given to more than one row; give each row its own key"),
                )
                .on(n);
                self.errors.borrow_mut().insert(err_key, d);
            }
            _ => {
                self.errors.borrow_mut().remove(&err_key);
            }
        }
    }
}

/// The hint on a `For`, `List` or `Table` given something that is not a list.
const NOT_A_LIST: &str =
    "give a list: range(n) repeats a count, keys(r) and values(r) walk a record's fields";

/// The hint on a table given more rows than the list limit.
const PAGE_ROWS: &str =
    "page the rows with pageSize, or show them in a grid the host draws, through a <Slot>";
