// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `keys` an `onKey` listens to: each written key must name a key, a list holds at most
//! [`views_runtime::MAX_KEYS`] of them, and a list with no `onKey` beside it does nothing.

use views_expr::{Expr, Value};
use views_ir::{Diagnostic, Node, Severity};
use views_runtime::{MAX_KEYS, NAMED_KEYS, parse_key};

fn bad(n: &Node, msg: String, hint: &str, out: &mut Vec<Diagnostic>) {
    out.push(
        Diagnostic::new("bad-value", Severity::Error, format!("keys: {msg}"))
            .on(n)
            .hint(hint),
    );
}

pub(super) fn check(n: &Node, out: &mut Vec<Diagnostic>) {
    let Some(src) = n.bindings.get("keys") else {
        return;
    };
    if !n.has(views_runtime::ON_KEY) {
        out.push(
            Diagnostic::new(
                "missing-prop",
                Severity::Warning,
                "keys: nothing listens to these keys",
            )
            .on(n)
            .hint("add onKey={...} with the actions the keys run"),
        );
    }
    let Ok(Expr::List(items)) = views_expr::parse(src) else {
        return;
    };
    if items.len() > MAX_KEYS {
        let msg = format!("{} keys is more than {MAX_KEYS}", items.len());
        bad(n, msg, "list fewer keys", out);
    }
    let hint = format!(
        "write modifiers (ctrl, alt, shift, meta) and a key joined by +, like \"ctrl+k\"; a key is one character or one of {}; for a character that is no letter write what shift types, like \"?\", not \"shift+/\"",
        NAMED_KEYS.join(", ")
    );
    for item in &items {
        match item {
            Expr::Lit(Value::Str(k)) if parse_key(k).is_none() => {
                bad(n, format!("\"{k}\" is no key"), &hint, out);
            }
            Expr::Lit(Value::Str(_)) => {}
            Expr::Lit(v) => bad(n, format!("{} is no key", v.to_text()), &hint, out),
            _ => {}
        }
    }
}
