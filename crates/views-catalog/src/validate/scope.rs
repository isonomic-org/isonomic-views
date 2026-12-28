// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The loop names visible at a node: the item and position of each enclosing `For` and
//! `List`, and the row and position of each enclosing `Table`. A table's row is in scope inside its `Column`
//! cells and in its own per-row props, not in the props of a `Column`, which are read once
//! for the whole table.

use views_ir::{Diagnostic, Doc, Node, Severity};

/// The names a node brings into scope for what it repeats, if any.
pub(super) fn own_vars(n: &Node) -> Vec<String> {
    let item = match n.tag.as_str() {
        "For" | "List" => "item",
        "Table" => "row",
        _ => return vec![],
    };
    vec![
        n.prop("as").unwrap_or(item).to_string(),
        n.prop("index").unwrap_or("index").to_string(),
    ]
}

/// Whether prop `name` of `n` is evaluated once per item, with the node's own names in scope.
pub(super) fn sees_own(n: &Node, name: &str) -> bool {
    match n.tag.as_str() {
        "For" => name == "key",
        "Table" => matches!(name, "key" | "onRowClick"),
        _ => false,
    }
}

/// Names visible at a node: the loop names of every enclosing `For`, and of every enclosing
/// `Table` the node is not a direct child of, innermost first; then `form` inside a `Form`.
pub(super) fn scope_vars(doc: &Doc, n: &Node) -> Vec<String> {
    let mut vars: Vec<String> = doc
        .ancestors(n.id)
        .filter(|a| !(a.tag == "Table" && n.parent == Some(a.id)))
        .flat_map(own_vars)
        .collect();
    if doc.ancestors(n.id).any(|a| a.tag == "Form") {
        vars.push(FORM.to_string());
    }
    vars
}

/// What a formula inside a `Form` reads of it: `form.valid`, `form.dirty`, `form.errors`.
pub(super) const FORM: &str = "form";

/// The names a formula reads as state or as the event; a loop variable named like one hides
/// it inside the loop.
pub(super) const RESERVED: [&str; 7] = [
    "local", "saved", "shared", "data", "request", "event", "host",
];

/// `shadowed-name` on a loop whose item or index is named like a scope or `event`: inside
/// the loop the name means the loop variable, for reads and writes alike.
pub(super) fn check_names(n: &Node, out: &mut Vec<Diagnostic>) {
    for (prop, name) in ["as", "index"].into_iter().zip(own_vars(n)) {
        if RESERVED.contains(&name.as_str()) {
            out.push(
                Diagnostic::new(
                    "shadowed-name",
                    Severity::Warning,
                    format!("{prop}=\"{name}\" hides {name} inside this loop"),
                )
                .on(n)
                .hint("choose another name, such as row"),
            );
        }
    }
}
