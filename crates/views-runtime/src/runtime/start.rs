// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What an edit does to state: the starting records are merged into `local` and `shared`.

use views_expr::Value;
use views_ir::NodeId;

use super::{Frame, Runtime};
use crate::store::add_missing;

impl Runtime {
    /// Merge the root's starting records into state after the document changed: a field the
    /// state lacks, at any depth, gets its starting value; a value the state holds is kept,
    /// null included. A field whose starting value was null and that still holds null takes
    /// a new starting value, so a start that waited for something (`data` not loaded yet)
    /// fills in on the next edit.
    pub(super) fn merge_starts(&self) {
        let Some(root) = self.doc.root else { return };
        let li = self.eval_root_init(root, "local");
        if li != *self.local_init.borrow() {
            let mut local = self.local.borrow_mut();
            if let Some(next) = add_missing(&local, &li) {
                *local = next;
            }
            let mut fills = vec![];
            null_fills(
                &local,
                &self.local_init.borrow(),
                &li,
                &mut vec![],
                &mut fills,
            );
            for (path, v) in fills {
                *local = local.with_path(&path, v);
            }
            drop(local);
            *self.local_init.borrow_mut() = li;
            self.invalidate("local");
        }
        self.merge_saved_start(self.eval_root_init(root, "saved"));
        let si = self.eval_root_init(root, "shared");
        if si != *self.shared_init.borrow() {
            self.store.borrow_mut().init(&si);
            let mut fills = vec![];
            let now = self.store.borrow().get();
            null_fills(
                &now,
                &self.shared_init.borrow(),
                &si,
                &mut vec![],
                &mut fills,
            );
            for (path, v) in fills {
                self.store.borrow_mut().set(&path, v);
            }
            *self.shared_init.borrow_mut() = si;
            // The runtime's own start: seen now, so it asks no second frame.
            self.sync();
        }
    }

    fn eval_root_init(&self, root: NodeId, prop: &str) -> Value {
        match self.doc.nodes[&root].binding(prop) {
            Some(_) => match self.eval(root, prop, &Frame::root()) {
                v @ Value::Map(_) => v,
                _ => Value::empty_map(),
            },
            None => Value::empty_map(),
        }
    }
}

/// The paths, under `at`, where `current` and the old start `old` both hold null and the new
/// start `new` holds a value: nobody wrote there, so the new starting value applies.
fn null_fills(
    current: &Value,
    old: &Value,
    new: &Value,
    at: &mut Vec<String>,
    out: &mut Vec<(Vec<String>, Value)>,
) {
    let (Value::Map(cur), Value::Map(old), Value::Map(new)) = (current, old, new) else {
        return;
    };
    for (k, nv) in new.iter() {
        let (Some(cv), Some(ov)) = (cur.get(k), old.get(k)) else {
            continue;
        };
        at.push(k.clone());
        if cv.is_null() && ov.is_null() && !nv.is_null() {
            out.push((at.clone(), nv.clone()));
        } else {
            null_fills(cv, ov, nv, at, out);
        }
        at.pop();
    }
}
