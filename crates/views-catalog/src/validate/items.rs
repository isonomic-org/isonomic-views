// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `items` of a `List`, where they are written as constants: the `icon` of an item record
//! must be a name from the icon set. An unknown name is a warning, since the list still draws
//! the item with its usual marker; a computed name is not checked here. A list needs `items`
//! or `Item` children; with `Item` children its `items` are ignored.

use views_expr::{Expr, Value};
use views_ir::{Diagnostic, Doc, Node, Severity};

use crate::icons;

pub(super) fn check(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    let written = (n.children.iter())
        .filter_map(|k| doc.nodes.get(k))
        .any(|k| k.is("Item"));
    match (written, n.has("items")) {
        (true, true) => out.push(
            Diagnostic::new(
                "ignored-prop",
                Severity::Warning,
                "<List> has <Item> children, so its items are ignored",
            )
            .on(n)
            .hint("remove items, or the <Item> children"),
        ),
        (false, false) => out.push(
            Diagnostic::new(
                "missing-prop",
                Severity::Error,
                "<List> needs items, or <Item> children",
            )
            .on(n)
            .hint("items: Texts, or records {title, description, badge, icon}."),
        ),
        _ => {}
    }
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
