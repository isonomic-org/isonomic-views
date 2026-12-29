// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! How many arguments each plain standard function takes. Checked before any value is looked
//! at, so a wrong count is an error of the formula even while its data is still missing.

use crate::eval::{ErrorKind, EvalError};

/// The argument counts `name` accepts, or `None` when any count is fine.
fn counts(name: &str) -> Option<&'static [usize]> {
    Some(match name {
        "today" | "now" | "random" => &[0],
        "abs" | "floor" | "ceil" | "sqrt" | "len" | "upper" | "lower" | "trim" | "text"
        | "isEmail" | "reverse" | "first" | "last" | "unique" | "keys" | "values" | "year"
        | "month" | "day" | "weekday" | "relativeTime" | "duration" | "num" | "shuffle"
        | "title" => &[1],
        "round" | "join" | "range" | "number" | "percent" | "formatTime" | "formatDate"
        | "formatDateTime" | "compact" => &[1, 2],
        "pow" | "contains" | "startsWith" | "endsWith" | "split" | "merge" | "addDays"
        | "addMonths" | "daysBetween" | "indexOf" | "repeat" | "randomInt" | "match" => &[2],
        "slice" | "padStart" | "padEnd" => &[2, 3],
        "clamp" | "replace" => &[3],
        "plural" => &[2, 3],
        "currency" => &[1, 2, 3],
        "date" => &[1, 3],
        _ => return None,
    })
}

/// An error when `name` does not take `n` arguments.
pub(crate) fn check(name: &str, n: usize) -> Result<(), EvalError> {
    let ok = match name {
        "min" | "max" | "sum" | "avg" | "count" => (1..=64).contains(&n),
        _ => counts(name).is_none_or(|c| c.contains(&n)),
    };
    if ok {
        return Ok(());
    }
    let want = match name {
        "min" | "max" | "sum" | "avg" | "count" => "1 to 64".to_string(),
        _ => match counts(name).unwrap_or(&[]) {
            [one] => one.to_string(),
            [lo, hi] if hi - lo == 1 => format!("{lo} to {hi}"),
            [a, b] => format!("{a} or {b}"),
            [lo, .., hi] => format!("{lo} to {hi}"),
            [] => String::new(),
        },
    };
    Err(EvalError::new(
        ErrorKind::Function,
        format!("{name}() takes {want} arguments, got {n}"),
    ))
}
