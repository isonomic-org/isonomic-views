// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reading and writing state at a path.

use views_expr::Value;

use super::{Runtime, paths};

impl Runtime {
    /// Read state at a path (`["shared", "seats"]`).
    pub fn get(&self, path: &[String]) -> Value {
        match path.first().map(String::as_str) {
            Some("local") => self.local.borrow().at_path(&path[1..]),
            Some("saved") => self.saved_value().at_path(&path[1..]),
            Some("shared") => self.store.borrow().get().at_path(&path[1..]),
            Some("data") => Value::map(self.data.borrow().clone()).at_path(&path[1..]),
            Some("request") => self.requests.borrow().value().at_path(&path[1..]),
            _ => Value::Null,
        }
    }

    /// Write state at a path. Only `local` and `shared` are writable.
    pub fn set(&self, path: &[String], value: Value) -> Result<(), String> {
        self.writable(path)?;
        match path.first().map(String::as_str) {
            Some("local") => {
                let before = self.local.borrow().clone();
                // Storing what is already there changes nothing, so nothing is recomputed.
                if paths::holds(&before, &path[1..], &value) {
                    return Ok(());
                }
                let next = before.with_path(&path[1..], value.clone());
                self.check_size(path, &value, &before, &next)?;
                *self.local.borrow_mut() = next;
            }
            Some("saved") => {
                let before = self.saved_value();
                if paths::holds(&before, &path[1..], &value) {
                    return Ok(());
                }
                let next = before.with_path(&path[1..], value.clone());
                self.check_size(path, &value, &before, &next)?;
                self.store_saved(next)?;
            }
            Some("shared") => {
                // A change another viewer made since the last sync is picked up with this one.
                let missed = self.store.borrow().version() != self.seen_version.get();
                let before = self.store.borrow().get();
                if paths::holds(&before, &path[1..], &value) {
                    self.sync();
                    return Ok(());
                }
                let next = before.with_path(&path[1..], value.clone());
                self.check_size(path, &value, &before, &next)?;
                self.store.borrow_mut().set(&path[1..], value);
                self.seen_version.set(self.store.borrow().version());
                if missed {
                    self.invalidate("shared");
                }
            }
            _ => {
                return Err(format!(
                    "'{}' is not writable state; use local.* or shared.*",
                    path.join(".")
                ));
            }
        }
        self.invalidate(&path.join("."));
        Ok(())
    }
}
