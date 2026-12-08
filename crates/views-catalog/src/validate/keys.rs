// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `keys` an `onKey` listens to: each written key must name a key a reader can press, a
//! list holds at most [`views_runtime::MAX_KEYS`] of them, and a list with no `onKey` beside
//! it does nothing.

use views_expr::{Expr, Value};
use views_ir::{Diagnostic, Node, Severity};
use views_runtime::{MAX_KEYS, NAMED_KEYS, option_key, parse_key};

fn bad(n: &Node, msg: String, hint: &str, out: &mut Vec<Diagnostic>) {
    out.push(
        Diagnostic::new("bad-value", Severity::Error, format!("keys: {msg}"))
            .on(n)
            .hint(hint),
    );
}

pub(super) fn check(n: &Node, out: &mut Vec<Diagnostic>) {
    // `keys="?"` is reported elsewhere: the prop takes braces.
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
    // One written key, `keys={"?"}`, is read as a list of one, as the runtime reads it;
    // `null` lists no keys.
    let items = match views_expr::parse(src) {
        Ok(Expr::List(items)) => items,
        Ok(Expr::Lit(Value::Null)) => return,
        Ok(lit @ Expr::Lit(_)) => vec![lit],
        _ => return,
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
            Expr::Lit(Value::Str(k)) if parse_key(k).is_none() => match by_option(k) {
                Some(key) => {
                    let msg = format!(
                        "no press is named \"{k}\": with alt a key is named by the key, not by what Option types"
                    );
                    bad(n, msg, &format!("write \"{key}\""), out);
                }
                None => bad(n, format!("\"{k}\" is no key"), &hint, out),
            },
            Expr::Lit(Value::Str(_)) => {}
            Expr::Lit(v) => bad(n, format!("{} is no key", v.to_text()), &hint, out),
            _ => {}
        }
    }
}

/// `k` with its last character, one only Option types, written as the key that types it,
/// when that names a key: `"alt+÷"` is `"alt+/"`.
fn by_option(k: &str) -> Option<String> {
    let t = k.trim();
    let c = t.chars().last()?;
    let key = format!("{}{}", &t[..t.len() - c.len_utf8()], option_key(c)?);
    parse_key(&key).map(|_| key)
}
