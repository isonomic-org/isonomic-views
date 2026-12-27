// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Random numbers. A formula holds no generator of its own: every draw is a lookup of
//! [`RANDOM`], which the scope answers with the next number of a generator the host seeds.
//! A scope that gives none, as while a view is drawn, makes these functions an error, so a
//! drawn value never changes from one frame to the next.

use crate::{
    Value,
    eval::{ErrorKind, EvalError, EvalResult, Evaluator, type_err},
};

/// The scope name that gives the next random number in `[0, 1)`, or nothing outside an
/// action.
pub const RANDOM: &str = "$random";

/// The functions this module answers.
pub(crate) const NAMES: &[&str] = &["random", "randomInt", "shuffle"];

/// The fewest and most arguments of `name`.
pub(crate) fn arity(name: &str) -> (usize, usize) {
    match name {
        "random" => (0, 0),
        "randomInt" => (2, 2),
        _ => (1, 1),
    }
}

fn draw(ev: &Evaluator<'_>, name: &str) -> Result<f64, EvalError> {
    match ev.outer(RANDOM) {
        Some(Value::Num(x)) if (0.0..1.0).contains(&x) => Ok(x),
        _ => Err(EvalError::new(
            ErrorKind::Function,
            format!("{name}() only works in an action, such as onClick"),
        )),
    }
}

/// Call `name` with evaluated arguments `v`; the caller has checked the arity.
pub(crate) fn call(ev: &mut Evaluator<'_>, name: &str, v: &[Value]) -> EvalResult {
    Ok(match name {
        "random" => Value::Num(draw(ev, name)?),
        "randomInt" => {
            let bound = |x: &Value| match x {
                Value::Num(n) if n.is_finite() => Ok(n.round()),
                other => Err(type_err(name, other)),
            };
            let (a, b) = (bound(&v[0])?, bound(&v[1])?);
            let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
            let span = hi - lo + 1.0;
            let x = draw(ev, name)?;
            Value::Num((lo + (x * span).floor()).min(hi))
        }
        _ => {
            let Value::List(items) = &v[0] else {
                return Err(type_err(name, &v[0]));
            };
            ev.tick(items.len() as u64)?;
            let mut out: Vec<Value> = items.iter().cloned().collect();
            // Fisher and Yates: each position takes one of the items not placed yet.
            for i in (1..out.len()).rev() {
                let j = ((draw(ev, name)? * (i + 1) as f64) as usize).min(i);
                out.swap(i, j);
            }
            Value::list(out)
        }
    })
}
