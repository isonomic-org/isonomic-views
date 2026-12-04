// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text functions that count in characters: finding, padding and repeating.

use crate::{
    Value,
    eval::{EvalResult, Evaluator, type_err},
};

/// The functions this module answers.
pub(crate) const NAMES: &[&str] = &["indexOf", "padStart", "padEnd", "repeat"];

/// Call `name` with evaluated arguments `v`; the caller has checked the arity.
pub(crate) fn call(ev: &mut Evaluator<'_>, name: &str, v: &[Value]) -> EvalResult {
    Ok(match name {
        "indexOf" => match &v[0] {
            Value::List(l) => {
                ev.tick(l.len() as u64)?;
                position(l.iter().position(|x| *x == v[1]))
            }
            other => {
                let (s, find) = (other.to_text(), v[1].to_text());
                ev.tick(s.len() as u64 / 64)?;
                position(s.find(&find).map(|at| s[..at].chars().count()))
            }
        },
        "padStart" | "padEnd" => {
            let s = v[0].to_text();
            let want = count(name, &v[1])?;
            let fill = v.get(2).map_or(" ".to_string(), Value::to_text);
            let have = s.chars().count();
            if want <= have || fill.is_empty() {
                return Ok(Value::str(s));
            }
            let need = want - have;
            ev.check_text(s.len().saturating_add(pad_bytes(&fill, need)))?;
            ev.tick(need as u64 / 64)?;
            let pad: String = fill.chars().cycle().take(need).collect();
            Value::str(if name == "padStart" {
                pad + &s
            } else {
                s + &pad
            })
        }
        "repeat" => {
            let s = v[0].to_text();
            let n = count(name, &v[1])?;
            ev.check_text(s.len().saturating_mul(n))?;
            ev.tick(n as u64 / 64)?;
            Value::str(s.repeat(n))
        }
        _ => Value::Null,
    })
}

/// A count from a number: whole, and never below zero.
fn count(name: &str, v: &Value) -> Result<usize, crate::EvalError> {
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
