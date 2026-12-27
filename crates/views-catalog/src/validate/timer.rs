// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The period of a `Timer`, where it is written as a constant: a number of seconds above 0,
//! as the runtime reads it (text that reads as a number counts). One that is no number, 0
//! or below never runs, and one below the least is held to it. A period read from state is
//! checked when the timer starts.

use views_expr::Value;
use views_ir::{Diagnostic, Node, Severity};
use views_runtime::MIN_TIMER_SECONDS;

/// What a constant `every` holds: Some number of seconds, or Some(None) when it is no
/// number; nothing when it is not a constant. A word in `every="soon"` is already reported
/// as no number.
fn period(n: &Node) -> Option<Option<f64>> {
    if let Some(s) = n.props.get("every") {
        return super::limits::number(s).map(Some);
    }
    let e = views_expr::parse(n.bindings.get("every")?).ok()?;
    if !views_expr::deps(&e).is_empty() {
        return None;
    }
    // A constant that fails, like `1/0`, is null when the timer reads it.
    let v = views_expr::evaluate(&e, &views_expr::Empty, views_expr::Limits::default());
    Some(match v {
        Ok(Value::Num(x)) => Some(x),
        Ok(Value::Str(s)) => s.trim().parse::<f64>().ok(),
        _ => None,
    })
}

pub(super) fn check(n: &Node, out: &mut Vec<Diagnostic>) {
    let Some(every) = period(n) else {
        return;
    };
    let least = views_expr::fmt_num(MIN_TIMER_SECONDS);
    let msg = match every {
        None => "not a number of seconds; this timer never runs".to_string(),
        Some(v) if !v.is_finite() || v <= 0.0 => {
            format!("{} seconds; this timer never runs", views_expr::fmt_num(v))
        }
        Some(v) if v < MIN_TIMER_SECONDS => format!(
            "{} seconds is below the least; it runs every {least} seconds",
            views_expr::fmt_num(v)
        ),
        Some(_) => return,
    };
    out.push(
        Diagnostic::new("bad-value", Severity::Warning, format!("every: {msg}"))
            .on(n)
            .hint(format!(
                "use a number of seconds, {least} or more, like every={{2}}"
            )),
    );
}

/// `misplaced` on a `Watch` inside a `For`: a watcher there is never shown, so it never runs.
pub(super) fn check_watch(doc: &views_ir::Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    if doc
        .ancestors(n.id)
        .any(|a| a.tag == "For" || a.tag == "Table")
    {
        out.push(
            Diagnostic::new(
                "misplaced",
                Severity::Warning,
                "a Watch inside a For or a Table never runs",
            )
            .on(n)
            .hint("put it outside the loop and watch the whole list"),
        );
    }
}
