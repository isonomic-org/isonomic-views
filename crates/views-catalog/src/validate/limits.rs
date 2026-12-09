// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The limits of the pickers, where they are written as constants: `min` and `max` on a
//! `TimePicker` must read as a time of day and on a `MonthPicker` as a month, and `max` on a
//! `TagInput` is a whole number of tags. The `colors` of a `ColorPicker`, written as a list
//! of texts, are palette names, the `length` of a `CodeInput` is 1 to 12 digits and the
//! `cols` of a `Grid` a whole number from 1 to 6. A computed limit is read when the field is
//! checked; one that reads as nothing is no limit.

use views_ir::{Diagnostic, Node, Severity};

/// A number written as a constant: a finite one. `NaN`, `inf` and `1e400` are no number.
pub(super) fn number(s: &str) -> Option<f64> {
    s.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

/// `prop` written as a number: a literal one that is finite (any other literal is already
/// reported as no number), or a binding of digits, like `max={12}`. A word in a binding,
/// like `max={inf}`, is a name, and formulas have no exponent (`max={1e400}`), so both are
/// left to the formula checks.
pub(super) fn written(n: &Node, prop: &str) -> Option<f64> {
    match n.props.get(prop) {
        Some(s) => number(s),
        None => {
            // As a formula writes a number: an optional minus, digits, and a fraction after
            // a point. Any other shape is left to the formula checks, so it is told once.
            let s = n.bindings.get(prop)?.trim();
            let body = s.strip_prefix('-').unwrap_or(s);
            let (int, frac) = body.split_once('.').unwrap_or((body, "0"));
            let all = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
            (all(int) && all(frac)).then(|| s.parse().ok()).flatten()
        }
    }
}

fn bad(n: &Node, prop: &str, msg: String, hint: &str, out: &mut Vec<Diagnostic>) {
    out.push(
        Diagnostic::new("bad-value", Severity::Error, format!("{prop}: {msg}"))
            .on(n)
            .hint(hint),
    );
}

pub(super) fn check(n: &Node, out: &mut Vec<Diagnostic>) {
    match n.tag.as_str() {
        "TimePicker" => {
            for prop in ["min", "max"] {
                let v = n.props.get(prop).filter(|v| !v.trim().is_empty());
                if let Some(v) = v.filter(|v| views_expr::parse_clock(v).is_none()) {
                    let msg = format!("'{v}' is not a time of day");
                    bad(
                        n,
                        prop,
                        msg,
                        "write a time on either clock, like \"09:00\", \"17:30\" or \"5:30 PM\"",
                        out,
                    );
                }
            }
        }
        "MonthPicker" => {
            for prop in ["min", "max"] {
                let v = n.props.get(prop).filter(|v| !v.trim().is_empty());
                let read = |v: &str| {
                    views_expr::parse_month(v).is_some() || views_expr::parse_date(v).is_some()
                };
                if let Some(v) = v.filter(|v| !read(v)) {
                    let msg = format!("'{v}' is not a month");
                    bad(n, prop, msg, "write YYYY-MM, like \"2027-03\"", out);
                }
            }
        }
        "TagInput" => {
            let Some(v) = written(n, "max") else {
                return;
            };
            if v < 0.0 || v.fract() != 0.0 || !v.is_finite() {
                let msg = format!("{v} is not a number of tags");
                bad(n, "max", msg, "use a whole number, 0 or more", out);
            }
        }
        "ColorPicker" | "Chart" => {
            let Some(Ok(views_expr::Expr::List(items))) =
                n.bindings.get("colors").map(|s| views_expr::parse(s))
            else {
                return;
            };
            for item in &items {
                let views_expr::Expr::Lit(views_expr::Value::Str(name)) = item else {
                    continue;
                };
                if !crate::tokens::PALETTE.contains(&name.trim()) {
                    let msg =
                        format!("'{name}' is not a palette color; raw colors are not allowed");
                    let hint = format!("use one of: {}", crate::tokens::PALETTE.join(", "));
                    bad(n, "colors", msg, &hint, out);
                }
            }
            // An empty list offers no swatch, so nothing can be picked. A list of names that
            // are no palette colors is already reported once per name above.
            if items.is_empty() {
                let msg = "the list is empty, so there is nothing to pick";
                let hint =
                    "name at least one palette color, or leave colors out for the default ones";
                bad(n, "colors", msg.into(), hint, out);
            }
        }
        "CodeInput" => {
            // A constant as it is written: `length="6"`, or a literal in `length={6}`. Text
            // that is no number in `length="six"` is already reported as no number.
            let text = match (n.props.get("length"), n.bindings.get("length")) {
                (Some(s), _) if number(s).is_none() => return,
                (Some(s), _) => s.trim().to_string(),
                (None, Some(src)) if written(n, "length").is_some() => src.trim().to_string(),
                (None, Some(src)) => match views_expr::parse(src) {
                    Ok(views_expr::Expr::Lit(v)) => v.to_text().trim().to_string(),
                    _ => return,
                },
                (None, None) => return,
            };
            let most = views_runtime::MAX_CODE_LENGTH as f64;
            let whole = |v: &f64| (1.0..=most).contains(v) && v.fract() == 0.0;
            if !text.parse::<f64>().is_ok_and(|v| whole(&v)) {
                let msg = format!("'{text}' is not a number of digits");
                bad(n, "length", msg, "use a whole number from 1 to 12", out);
            }
        }
        "Slider" | "NumberInput" => {
            if let (Some(lo), Some(hi)) = (constant(n, "min"), constant(n, "max"))
                && lo > hi
            {
                let msg = format!(
                    "min {} is above max {}",
                    views_expr::fmt_num(lo),
                    views_expr::fmt_num(hi)
                );
                out.push(
                    Diagnostic::new("bad-value", Severity::Warning, format!("max: {msg}"))
                        .on(n)
                        .hint("swap them; until then the control swaps them itself"),
                );
            }
        }
        "Grid" => {
            // A number of columns written as a constant: a whole number from 1 to 6. The
            // grid keeps any other number to that range when it is drawn.
            let Some(v) = constant(n, "cols") else {
                return;
            };
            if !(1.0..=6.0).contains(&v) || v.fract() != 0.0 {
                let msg = format!("{} is not 1 to 6 columns", views_expr::fmt_num(v));
                out.push(
                    Diagnostic::new("bad-value", Severity::Warning, format!("cols: {msg}"))
                        .on(n)
                        .hint("use a whole number from 1 to 6; until then the grid keeps to that range"),
                );
            }
        }
        "DatePicker" => {
            let on = |prop: &str| n.props.get(prop).is_some_and(|v| v != "false");
            if on("time") && on("range") {
                out.push(
                    Diagnostic::new(
                        "bad-value",
                        Severity::Warning,
                        "time: a picker with `range` picks days only",
                    )
                    .on(n)
                    .hint("use two pickers with `time`, one for the start and one for the end"),
                );
            }
        }
        _ => {}
    }
}

/// A number prop as a constant: `min="10"`, or a formula that reads nothing, like `min={-2}`.
fn constant(n: &Node, prop: &str) -> Option<f64> {
    if let Some(s) = n.props.get(prop) {
        return number(s);
    }
    let e = views_expr::parse(n.bindings.get(prop)?).ok()?;
    if !views_expr::deps(&e).is_empty() {
        return None;
    }
    let v = views_expr::evaluate(&e, &views_expr::Empty, views_expr::Limits::default()).ok()?;
    v.as_num()
}
