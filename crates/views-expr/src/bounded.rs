// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text built under the text limit: a value shown as text stops being built once it is
//! longer than `max_text`, so a list of long texts never grows past the limit in memory.

use crate::{
    Value, date,
    eval::{EvalError, Evaluator},
};

/// The functions that build new text, whose result is held to the text limit.
const BUILDS: &[&str] = &[
    "text",
    "upper",
    "lower",
    "title",
    "trim",
    "formatDate",
    "formatTime",
    "formatDateTime",
    "relativeTime",
    "plural",
    "currency",
    "number",
    "percent",
    "compact",
    "duration",
];

/// `v.to_text()`, held to the text limit: built text stops once it is longer than both the
/// limit and the longest text it holds. A text is given back as it is, whatever its length.
pub(crate) fn text(ev: &Evaluator<'_>, v: &Value) -> Result<String, EvalError> {
    if let Value::Str(s) = v {
        return Ok(s.to_string());
    }
    match within(v, ev.limits.max_text.max(longest(v))) {
        Some(s) => Ok(s),
        None => ev.check_text(usize::MAX).map(|()| String::new()),
    }
}

/// Refuse text of `len` bytes built from texts of at most `given` bytes when it is longer
/// than the limit and than what it was built from. Text passed on at its length is kept,
/// however long a host made it.
pub(crate) fn keep(ev: &Evaluator<'_>, len: usize, given: usize) -> Result<(), EvalError> {
    if len > given {
        ev.check_text(len)?;
    }
    Ok(())
}

/// The longest text in `v`: itself, or an item or field of it.
pub(crate) fn longest(v: &Value) -> usize {
    let one = |v: &Value| v.as_str().map_or(0, str::len);
    match v {
        Value::List(l) => l.iter().map(one).max().unwrap_or(0),
        Value::Map(m) => m.values().map(one).max().unwrap_or(0),
        other => one(other),
    }
}

/// The result of function `name`, refused when the function built text past the limit (see
/// [`keep`]). A function that gives back an argument or an item unchanged (`coalesce`,
/// `first`, `max`) passes it on.
pub(crate) fn result(
    ev: &Evaluator<'_>,
    name: &str,
    v: Value,
    args: &[Value],
) -> Result<Value, EvalError> {
    if let Value::Str(s) = &v
        && BUILDS.contains(&name)
    {
        keep(ev, s.len(), args.iter().map(longest).max().unwrap_or(0))?;
    }
    Ok(v)
}

/// `v.to_text()` when it is at most `max` bytes long.
pub(crate) fn within(v: &Value, max: usize) -> Option<String> {
    let mut out = Out {
        buf: String::new(),
        max,
    };
    out.text(v)?;
    Some(out.buf)
}

struct Out {
    buf: String,
    max: usize,
}

impl Out {
    fn push(&mut self, s: &str) -> Option<()> {
        if self.buf.len().saturating_add(s.len()) > self.max {
            return None;
        }
        self.buf.push_str(s);
        Some(())
    }

    /// As [`Value::to_text`].
    fn text(&mut self, v: &Value) -> Option<()> {
        match v {
            Value::Str(s) => self.push(s),
            Value::List(l) => {
                for (i, item) in l.iter().enumerate() {
                    if i > 0 {
                        self.push(", ")?;
                    }
                    self.text(item)?;
                }
                Some(())
            }
            Value::Map(_) => self.json(v),
            other => self.push(&other.to_text()),
        }
    }

    /// As `v.to_json().to_string()`.
    fn json(&mut self, v: &Value) -> Option<()> {
        match v {
            Value::List(l) => {
                self.push("[")?;
                for (i, item) in l.iter().enumerate() {
                    if i > 0 {
                        self.push(",")?;
                    }
                    self.json(item)?;
                }
                self.push("]")
            }
            Value::Map(m) => {
                self.push("{")?;
                for (i, (k, item)) in m.iter().enumerate() {
                    if i > 0 {
                        self.push(",")?;
                    }
                    self.quoted(k)?;
                    self.push(":")?;
                    self.json(item)?;
                }
                self.push("}")
            }
            Value::Str(s) => self.quoted(s),
            Value::Date(d) => self.quoted(&date::iso(*d)),
            leaf => self.push(&leaf.to_json().to_string()),
        }
    }

    fn quoted(&mut self, s: &str) -> Option<()> {
        // A quoted text is at least as long as the text; check before escaping it.
        if self.buf.len().saturating_add(s.len()) > self.max {
            return None;
        }
        self.push(&serde_json::Value::String(s.to_string()).to_string())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::within;
    use crate::Value;

    #[test]
    fn it_matches_to_text_when_short_enough() {
        let mut m = BTreeMap::new();
        m.insert(
            "b\"q".to_string(),
            Value::list(vec![Value::Num(1.5), Value::Null]),
        );
        m.insert("a".to_string(), Value::str("x\ny"));
        m.insert("d".to_string(), Value::Date(0));
        let map = Value::map(m);
        let v = Value::list(vec![
            Value::str("one"),
            Value::Num(2.0),
            Value::Bool(true),
            Value::Null,
            Value::list(vec![Value::str("in"), map.clone()]),
            map,
            Value::Num(f64::NAN),
        ]);
        let full = v.to_text();
        assert_eq!(within(&v, full.len()).as_deref(), Some(full.as_str()));
        assert_eq!(within(&v, full.len() - 1), None);
    }
}
