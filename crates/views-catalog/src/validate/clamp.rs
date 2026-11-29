// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `lines` prop: a whole number of lines within the range the renderer honours.

use views_ir::{Diagnostic, Node, Severity};

/// The most lines a text can be clamped to.
pub const MAX_LINES: usize = 10;

/// A `lines` value as a line count, or `None` when it asks for no clamp or makes no sense.
pub fn lines(v: f64) -> Option<usize> {
    (v.fract() == 0.0 && v >= 1.0 && v <= MAX_LINES as f64).then_some(v as usize)
}

/// A constant `lines` outside the range is reported; a computed one is checked when drawn.
pub(super) fn check(n: &Node, out: &mut Vec<Diagnostic>) {
    let written = n.props.get("lines").or_else(|| n.bindings.get("lines"));
    let Some(v) = written.and_then(|s| s.trim().parse::<f64>().ok()) else {
        return;
    };
    if lines(v).is_none() {
        out.push(
            Diagnostic::new(
                "bad-value",
                Severity::Error,
                format!("lines: {v} is not a number of lines"),
            )
            .on(n)
            .hint(format!("use a whole number from 1 to {MAX_LINES}")),
        );
    }
}
