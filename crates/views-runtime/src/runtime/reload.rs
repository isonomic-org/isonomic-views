// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a host changes from outside: fresh `data` values, and state by dotted path.

use std::collections::BTreeSet;

use views_expr::Value;
use views_ir::{Diagnostic, NodeId, Severity};

use crate::Runtime;

impl Runtime {
    /// The host's data changed: forget what [`Host::data`](crate::Host::data) answered for
    /// `name` (every name when `None`) and ask again. Formulas that read it are recomputed;
    /// `local` and `shared` state are kept. A denial now drops the old value and is reported
    /// as before; a name the view does not read is not asked for.
    pub fn reload_data(&self, name: Option<&str>) {
        {
            let mut data = self.data.borrow_mut();
            match name {
                Some(n) => {
                    data.remove(n);
                }
                None => data.clear(),
            }
        }
        self.errors.borrow_mut().retain(|(id, key), _| {
            let Some(n) = key.strip_prefix("data.").filter(|_| *id == 0) else {
                return true;
            };
            name.is_some_and(|want| want != n)
        });
        self.invalidate(&name.map_or_else(|| "data".to_string(), |n| format!("data.{n}")));
        self.fetch_data(None);
    }

    /// Ask the host for every `data.<name>` the view reads that is not loaded yet. With
    /// `only`, the names read by those nodes: every other node's names were asked for when
    /// it arrived or last changed, and only `reload_data` forgets an answer, asking again.
    pub(crate) fn fetch_data(&self, only: Option<&BTreeSet<NodeId>>) {
        let mut names = BTreeSet::new();
        let nodes: Vec<&views_ir::Node> = match only {
            Some(ids) => ids.iter().filter_map(|id| self.doc.nodes.get(id)).collect(),
            None => self.doc.nodes.values().collect(),
        };
        self.count(nodes.len());
        for n in nodes {
            for prop in n.bindings.keys() {
                for d in &self
                    .parsed(n.id, prop)
                    .map_or_else(BTreeSet::new, |p| p.deps.clone())
                {
                    if let Some(rest) = d.strip_prefix("data.") {
                        names.insert(rest.split('.').next().unwrap_or(rest).to_string());
                    }
                }
            }
        }
        for name in names {
            if self.data.borrow().contains_key(&name) {
                continue;
            }
            let v = match self.host.data(&name) {
                Ok(v) => v,
                Err(e) => {
                    let d = Diagnostic::new("host-denied", Severity::Warning, e.to_string());
                    self.errors
                        .borrow_mut()
                        .insert((0, format!("data.{name}")), d);
                    Value::Null
                }
            };
            self.data.borrow_mut().insert(name, v);
            self.invalidate("data");
        }
    }

    /// Read state by a dotted path: `local.open`, `shared.seats`, `data.sales.total` or
    /// `request.orders.pending`. Anything else is null.
    pub fn state(&self, path: &str) -> Value {
        self.get(&split(path))
    }

    /// Write state by a dotted path. Only `local.*` and `shared.*` are writable; anything
    /// else, and a list longer than the limit, is an error and changes nothing.
    pub fn set_state(&self, path: &str, value: Value) -> Result<(), String> {
        let p = split(path);
        if p.len() < 2 || p.iter().any(String::is_empty) {
            return Err(format!("'{path}' does not name a field of local or shared"));
        }
        self.set(&p, value)
    }
}

fn split(path: &str) -> Vec<String> {
    path.split('.').map(str::to_string).collect()
}
