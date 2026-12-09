// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a host changes from outside: fresh `data` values, and state by dotted path.

use views_expr::Value;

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
        self.fetch_data();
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
