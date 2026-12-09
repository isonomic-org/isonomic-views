// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `lines` prop: a whole number of lines within the range the renderer honours; and the
//! `level` of a `Heading`, 1 to 4.

use views_ir::{Diagnostic, Node, Severity};

/// The most lines a text can be clamped to.
pub const MAX_LINES: usize = 10;

/// A `lines` value as a line count, or `None` when it asks for no clamp or makes no sense.
pub fn lines(v: f64) -> Option<usize> {
    (v.fract() == 0.0 && v >= 1.0 && v <= MAX_LINES as f64).then_some(v as usize)
}

/// The levels a `Heading` is drawn at: 1 is the largest.
pub const HEADING_LEVELS: std::ops::RangeInclusive<u8> = 1..=4;

/// The level a `Heading` is drawn at for a `level` value: below 1 is 1, above 4 is 4, and a
/// fraction drops to the level below. No number (`None` or `NaN`) is the default, 2.
pub fn heading_level(v: Option<f64>) -> u8 {
    match v.filter(|v| !v.is_nan()) {
        // The cast saturates, so a huge or infinite value is above 4 too.
        Some(v) => v.floor().clamp(lo(), hi()) as u8,
        None => 2,
    }
}

fn lo() -> f64 {
    f64::from(*HEADING_LEVELS.start())
}

fn hi() -> f64 {
    f64::from(*HEADING_LEVELS.end())
}

/// A constant `lines` outside the range is reported; a computed one is checked when drawn.
/// So is a constant `level` of a `Heading` that is not one of its four levels.
pub(super) fn check(n: &Node, out: &mut Vec<Diagnostic>) {
    if n.tag == "Heading"
        && let Some(v) = super::limits::written(n, "level")
        && (v.fract() != 0.0 || !(lo()..=hi()).contains(&v))
    {
        out.push(
            Diagnostic::new(
                "bad-value",
                Severity::Error,
                format!("level: {v} is not a heading level"),
            )
            .on(n)
            .hint("use 1, 2, 3 or 4; 1 is the largest"),
        );
    }
    let Some(v) = super::limits::written(n, "lines") else {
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
