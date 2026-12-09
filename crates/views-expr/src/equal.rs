// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `==` and `!=`: strict by kind, lists and records by content, one step per item compared.

use crate::{
    Value,
    eval::{EvalError, Evaluator},
};

/// Whether `a` and `b` are equal. Comparing two lists or records costs a step for every item
/// or field it looks at, so comparing large values is held to the step limit like any walk.
pub(crate) fn equal(ev: &mut Evaluator<'_>, a: &Value, b: &Value) -> Result<bool, EvalError> {
    Ok(match (a, b) {
        (Value::List(x), Value::List(y)) => {
            if x.len() != y.len() {
                return Ok(false);
            }
            for (p, q) in x.iter().zip(y.iter()) {
                ev.tick(1)?;
                if !equal(ev, p, q)? {
                    return Ok(false);
                }
            }
            true
        }
        (Value::Map(x), Value::Map(y)) => {
            if x.len() != y.len() {
                return Ok(false);
            }
            for ((kp, p), (kq, q)) in x.iter().zip(y.iter()) {
                ev.tick(1)?;
                if kp != kq || !equal(ev, p, q)? {
                    return Ok(false);
                }
            }
            true
        }
        _ => a == b,
    })
}
