// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The limits of the pickers, where they are written as constants: `min` and `max` on a
//! `TimePicker` must read as a time of day and on a `MonthPicker` as a month, and `max` on a
//! `TagInput` is a whole number of tags. A computed limit is read when the field is checked;
//! one that reads as nothing is no limit.

use views_ir::{Diagnostic, Node, Severity};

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
                        "write HH:MM, like \"09:00\" or \"17:30\"",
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
            let written = n.props.get("max").or_else(|| n.bindings.get("max"));
            let Some(v) = written.and_then(|s| s.trim().parse::<f64>().ok()) else {
                return;
            };
            if v < 0.0 || v.fract() != 0.0 || !v.is_finite() {
                let msg = format!("{v} is not a number of tags");
                bad(n, "max", msg, "use a whole number, 0 or more", out);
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
