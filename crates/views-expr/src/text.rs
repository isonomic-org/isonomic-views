// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text functions that count in characters: finding, matching, padding, repeating and title
//! case.

use crate::{
    EvalError, Value,
    eval::{ErrorKind, EvalResult, Evaluator, type_err},
    pattern::Pattern,
};

/// The functions this module answers.
pub(crate) const NAMES: &[&str] = &["indexOf", "padStart", "padEnd", "repeat", "title", "match"];

/// The fewest and most arguments each function here takes.
pub(crate) fn arity(name: &str) -> (usize, usize) {
    match name {
        "title" => (1, 1),
        "padStart" | "padEnd" => (2, 3),
        _ => (2, 2),
    }
}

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
        "title" => {
            let s = v[0].to_text();
            ev.tick(s.len() as u64 / 64)?;
            let t = title(&s);
            ev.check_text(t.len())?;
            Value::str(t)
        }
        "match" => {
            let src = v[1].to_text();
            let pat = Pattern::new(&src)
                .map_err(|e| EvalError::new(ErrorKind::Function, format!("match: {e}")))?;
            let s: Vec<char> = v[0].to_text().chars().collect();
            let mut spent = 0usize;
            let found = pat.find(&s, |threads| {
                spent += threads;
                let whole = spent / 64;
                spent %= 64;
                ev.tick(whole as u64)
            })?;
            found.map_or(Value::Null, |(a, b)| {
                Value::str(s[a..b].iter().collect::<String>())
            })
        }
        _ => Value::Null,
    })
}

/// Each word's first letter in upper case and the rest in lower case. A word is a run of
/// letters, digits and apostrophes, so "o'neil-smith" becomes "O'neil-Smith".
fn title(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut inside = false;
    for c in s.chars() {
        if inside {
            out.extend(c.to_lowercase());
        } else {
            out.extend(c.to_uppercase());
        }
        inside = c.is_alphanumeric() || c == '\'' || c == '\u{2019}';
    }
    out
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
