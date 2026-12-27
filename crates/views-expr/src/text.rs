// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text functions that find, pad, repeat, replace, split, join, title-case and match. Positions and counts are
//! in characters; text they build is held to the text limit (see [`crate::bounded::keep`]).

use crate::{
    Value,
    bounded::{self, keep},
    eval::{EvalError, EvalResult, Evaluator, type_err},
};

/// The functions this module answers.
pub(crate) const NAMES: &[&str] = &[
    "indexOf", "padStart", "padEnd", "repeat", "replace", "split", "join", "title", "match",
];

/// The fewest and most arguments of `name`.
pub(crate) fn arity(name: &str) -> (usize, usize) {
    match name {
        "padStart" | "padEnd" => (2, 3),
        "replace" => (3, 3),
        "join" => (1, 2),
        "title" => (1, 1),
        _ => (2, 2),
    }
}

/// Call `name` with evaluated arguments `v`; the caller has checked the arity.
pub(crate) fn call(ev: &mut Evaluator<'_>, name: &str, v: &[Value]) -> EvalResult {
    let text = |ev: &Evaluator<'_>, x: &Value| bounded::text(ev, x);
    Ok(match name {
        "indexOf" => match &v[0] {
            Value::List(l) => {
                ev.tick(l.len() as u64)?;
                position(l.iter().position(|x| *x == v[1]))
            }
            other => {
                let (s, find) = (text(ev, other)?, text(ev, &v[1])?);
                ev.tick(s.len() as u64 / 64)?;
                position(s.find(&find).map(|at| s[..at].chars().count()))
            }
        },
        "padStart" | "padEnd" => {
            let s = text(ev, &v[0])?;
            let want = count(name, &v[1])?;
            let fill = match v.get(2) {
                Some(f) => text(ev, f)?,
                None => " ".to_string(),
            };
            let have = s.chars().count();
            if want <= have || fill.is_empty() {
                return Ok(Value::str(s));
            }
            let need = want - have;
            keep(ev, s.len().saturating_add(pad_bytes(&fill, need)), s.len())?;
            ev.tick(need as u64 / 64)?;
            let pad: String = fill.chars().cycle().take(need).collect();
            Value::str(if name == "padStart" {
                pad + &s
            } else {
                s + &pad
            })
        }
        "repeat" => {
            let s = text(ev, &v[0])?;
            let n = count(name, &v[1])?;
            keep(ev, s.len().saturating_mul(n), s.len())?;
            ev.tick(n as u64 / 64)?;
            Value::str(s.repeat(n))
        }
        "replace" => {
            let find = text(ev, &v[1])?;
            if find.is_empty() {
                return Ok(v[0].clone());
            }
            let (s, with) = (text(ev, &v[0])?, text(ev, &v[2])?);
            // The length is known before the text is built.
            let hits = s.matches(find.as_str()).count();
            let len = (s.len() - hits * find.len()).saturating_add(hits.saturating_mul(with.len()));
            keep(ev, len, s.len().max(with.len()))?;
            Value::str(s.replace(&find, &with))
        }
        "split" => {
            let (s, sep) = (text(ev, &v[0])?, text(ev, &v[1])?);
            let parts: Vec<Value> = if sep.is_empty() {
                s.chars().map(|c| Value::str(c.to_string())).collect()
            } else {
                s.split(sep.as_str()).map(Value::str).collect()
            };
            ev.check_list(parts.len())?;
            Value::list(parts)
        }
        "join" => {
            let sep = match v.get(1) {
                Some(x) => text(ev, x)?,
                None => ", ".to_string(),
            };
            let items = match &v[0] {
                Value::Null => &[][..],
                other => other.as_list().ok_or_else(|| type_err(name, other))?,
            };
            let given = bounded::longest(&v[0]).max(sep.len());
            let mut s = String::new();
            for (i, item) in items.iter().enumerate() {
                let t = text(ev, item)?;
                let sep = if i > 0 { sep.as_str() } else { "" };
                keep(ev, s.len().saturating_add(sep.len() + t.len()), given)?;
                s.push_str(sep);
                s.push_str(&t);
            }
            Value::str(s)
        }
        "title" => Value::str(crate::pattern::title(&text(ev, &v[0])?)),
        "match" => {
            let (s, src) = (text(ev, &v[0])?, text(ev, &v[1])?);
            let p = crate::pattern::Pattern::read(&src)
                .map_err(|m| EvalError::new(crate::ErrorKind::Function, format!("match: {m}")))?;
            ev.tick(p.cost(&s) / 64)?;
            Value::Bool(p.found(&s))
        }
        _ => Value::Null,
    })
}

/// A count from a number: whole, and never below zero.
fn count(name: &str, v: &Value) -> Result<usize, EvalError> {
    let n = v.as_num().ok_or_else(|| type_err(name, v))?;
    Ok(if n.is_finite() {
        n.max(0.0) as usize
    } else {
        0
    })
}

/// The bytes in `need` characters taken from `fill` over and over; saturates, never overflows.
fn pad_bytes(fill: &str, need: usize) -> usize {
    let chars = fill.chars().count().max(1);
    let rest: usize = fill.chars().take(need % chars).map(char::len_utf8).sum();
    (need / chars)
        .saturating_mul(fill.len())
        .saturating_add(rest)
}

/// A found position, or -1 when nothing was found.
fn position(at: Option<usize>) -> Value {
    Value::Num(at.map_or(-1.0, |i| i as f64))
}
