// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `items` of a `List`, where they are written as constants: the `icon` of an item record
//! must be a name from the icon set. An unknown name is a warning, since the list still draws
//! the item with its usual marker; a computed name is not checked here.

use views_expr::{Expr, Value};
use views_ir::{Diagnostic, Node, Severity};

use crate::icons;

pub(super) fn check(n: &Node, out: &mut Vec<Diagnostic>) {
    let Some(Ok(Expr::List(items))) = n.bindings.get("items").map(|s| views_expr::parse(s)) else {
        return;
    };
    for item in &items {
        let Expr::Record(fields) = item else {
            continue;
        };
        for (field, v) in fields {
            let Expr::Lit(Value::Str(name)) = v else {
                continue;
            };
            if field == "icon" && !name.is_empty() && !icons::is_icon(name) {
                out.push(
                    Diagnostic::new(
                        "bad-value",
                        Severity::Warning,
                        format!("items: '{name}' is not a known icon"),
                    )
                    .on(n)
                    .hint(icons::icon_hint(name)),
                );
            }
        }
    }
}
