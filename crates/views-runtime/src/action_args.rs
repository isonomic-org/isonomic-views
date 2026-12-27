// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the state actions make of the values they find: how many arguments each takes, and
//! what `toggle`, `increment`, `append`, `insertAt` and `remove` do with a value of the wrong kind.

use views_expr::{Expr, Value};

use crate::{Frame, Runtime};

/// Fewest and most arguments an action takes; `None` for a name that is no action.
pub fn action_arity(name: &str) -> Option<(usize, usize)> {
    Some(match name {
        "set" | "append" | "remove" => (2, 2),
        "increment" => (1, 2),
        "query" => (2, 3),
        "insertAt" => (3, 3),
        "if" => (2, 3),
        "toggle" | "open" | "confirm" | "cancel" | "focus" | "scrollTo" => (1, 1),
        "undo" | "redo" => (0, 0),
        "reset" => (0, 1),
        "call" => (1, 3),
        "notify" => (1, 2),
        "copy" => (1, 1),
        "download" => (2, 2),
        "print" => (0, 0),
        "ask" => (1, 2),
        _ => return None,
    })
}

/// An error for an action given more arguments than it takes.
pub(crate) fn too_many(name: &str, given: usize) -> Option<String> {
    let (_, most) = action_arity(name)?;
    (given > most).then(|| {
        let s = if most == 1 { "" } else { "s" };
        format!("{name} takes at most {most} argument{s}; it was given {given}")
    })
}

impl Runtime {
    /// The opposite truth of the value at `p`: null counts as false, anything that is not
    /// true, false or null is refused.
    pub(crate) fn toggled(&self, p: &[String]) -> Result<Value, String> {
        match self.get(p) {
            Value::Null => Ok(Value::Bool(true)),
            Value::Bool(b) => Ok(Value::Bool(!b)),
            other => Err(format!(
                "{} holds a {}, not true or false",
                p.join("."),
                other.type_name()
            )),
        }
    }

    /// The number at `p` moved on by `by`: null counts as 0; anything else that is not a
    /// number, or a `by` that is not one, is refused.
    pub(crate) fn incremented(&self, p: &[String], by: &Value) -> Result<Value, String> {
        let Value::Num(by) = by else {
            return Err(format!("by is a {}, not a number", by.type_name()));
        };
        match self.get(p) {
            Value::Null => Ok(Value::Num(*by)),
            Value::Num(n) => Ok(Value::Num(n + by)),
            other => Err(format!(
                "{} holds a {}, not a number",
                p.join("."),
                other.type_name()
            )),
        }
    }

    /// For an `if` in an action list: the actions of the branch its condition takes (none
    /// for a missing `else`), or why it cannot run. None for any other action.
    pub(crate) fn branch_of(
        &self,
        call: &Expr,
        frame: &Frame,
        event: &Value,
    ) -> Option<Result<Vec<Expr>, String>> {
        let Expr::Call(name, args) = call else {
            return None;
        };
        if name != "if" {
            return None;
        }
        if !(2..=3).contains(&args.len()) {
            return Some(Err(format!(
                "if takes a condition, then and an optional else; it was given {} arguments",
                args.len()
            )));
        }
        let held = match self.run(&args[0], frame, Some(event)) {
            Ok(v) => v.truthy(),
            Err(e) => return Some(Err(e)),
        };
        Some(Ok(match args.get(if held { 1 } else { 2 }) {
            Some(Expr::List(items)) => items.clone(),
            Some(one) => vec![one.clone()],
            None => vec![],
        }))
    }

    /// The list at `p` for `append` and `remove`: null counts as an empty list, anything
    /// else that is not a list is refused.
    pub(crate) fn list_at(&self, p: &[String]) -> Result<Vec<Value>, String> {
        match self.get(p) {
            Value::Null => Ok(Vec::new()),
            Value::List(l) => Ok((*l).clone()),
            other => Err(format!(
                "{} holds a {}, not a list",
                p.join("."),
                other.type_name()
            )),
        }
    }

    /// The items of `l` that `remove` keeps. A condition removes every item it holds for; a
    /// number is a position, rounded down, and one past the end removes nothing; a negative
    /// number is refused; any other value removes every item equal to it.
    pub(crate) fn kept(
        &self,
        l: Vec<Value>,
        how: &Expr,
        frame: &Frame,
        event: &Value,
    ) -> Result<Vec<Value>, String> {
        if let f @ Expr::Lambda(..) = how {
            let mut kept = Vec::new();
            for it in l {
                let wrap = Expr::Call(
                    "any".into(),
                    vec![Expr::List(vec![Expr::Lit(it.clone())]), f.clone()],
                );
                if !self.run(&wrap, frame, Some(event))?.truthy() {
                    kept.push(it);
                }
            }
            return Ok(kept);
        }
        Ok(match self.run(how, frame, Some(event))? {
            Value::Num(i) if i < 0.0 => {
                return Err(format!("a position is 0 or more, not {i}"));
            }
            Value::Num(i) => {
                let at = i.floor();
                l.into_iter()
                    .enumerate()
                    .filter(|(k, _)| *k as f64 != at)
                    .map(|(_, v)| v)
                    .collect()
            }
            other => l.into_iter().filter(|v| *v != other).collect(),
        })
    }
}

/// `l` with `item` put before position `at`, rounded down. One past the end, or further,
/// adds it last; a negative position or one that is no number is refused.
pub(crate) fn inserted(mut l: Vec<Value>, at: &Value, item: Value) -> Result<Vec<Value>, String> {
    match at {
        Value::Num(i) if *i < 0.0 => Err(format!("a position is 0 or more, not {i}")),
        Value::Num(i) => {
            let at = (i.floor() as usize).min(l.len());
            l.insert(at, item);
            Ok(l)
        }
        other => Err(format!(
            "a position is a number, not a {}",
            other.type_name()
        )),
    }
}
