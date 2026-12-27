// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which state paths a write may name, and whether a write would store anything.

use views_expr::Value;

use crate::Runtime;

impl Runtime {
    /// Check that a write to `path` stores something: it names a field of `local` or
    /// `shared` (not a whole scope), and every list on the way has the position the path
    /// names. Writing through a missing record or a null is fine; the record is created.
    /// Writing through a number, a text, a true/false value or a date is not: it would throw
    /// that value away.
    pub(crate) fn writable(&self, path: &[String]) -> Result<(), String> {
        let root = match path.first().map(String::as_str) {
            Some("local") => self.local.borrow().clone(),
            Some("saved") => self.saved_value(),
            Some("shared") => self.store.borrow().get(),
            _ => {
                return Err(format!(
                    "'{}' is not writable state; use local.* or shared.*",
                    path.join(".")
                ));
            }
        };
        if path.len() < 2 {
            return Err(format!(
                "'{}' is a whole scope; name a field, like {}.count",
                path[0], path[0]
            ));
        }
        reachable(&root, path)
    }
}

/// Walk `path` (scope first) through `root`; an error names the first list that has no
/// such position, or the first value on the way that cannot hold a field.
fn reachable(root: &Value, path: &[String]) -> Result<(), String> {
    let mut cur = root.clone();
    for (k, seg) in path.iter().enumerate().skip(1) {
        cur = match &cur {
            Value::List(l) => {
                let at = path[..k].join(".");
                let Ok(i) = seg.parse::<usize>() else {
                    return Err(format!("{at} is a list; '{seg}' is not a position in it"));
                };
                match l.get(i) {
                    Some(v) => v.clone(),
                    None => {
                        return Err(format!("{at} has no item {i}; it holds {} items", l.len()));
                    }
                }
            }
            Value::Map(_) => cur.field(seg),
            // Nothing here yet: the write makes the records it needs.
            Value::Null => Value::Null,
            other => {
                let at = path[..k].join(".");
                let kind = other.type_name();
                return Err(format!("{at} holds a {kind}; it has no field '{seg}'"));
            }
        };
    }
    Ok(())
}

/// Whether `root` already holds `value` at `path`, every step on the way present (a field
/// that is absent is not a field that holds null).
pub(super) fn holds(root: &Value, path: &[String], value: &Value) -> bool {
    let mut cur = root;
    for seg in path {
        let next = match cur {
            Value::Map(m) => m.get(seg),
            Value::List(l) => seg.parse::<usize>().ok().and_then(|i| l.get(i)),
            _ => None,
        };
        match next {
            Some(v) => cur = v,
            None => return false,
        }
    }
    cur == value
}
