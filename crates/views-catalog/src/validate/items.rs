// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `items` of a `List`, where they are written as constants: the `icon` of an item record
//! must be a name from the icon set. An unknown name is a warning, since the list still draws
//! the item with its usual marker; a computed name is not checked here. A list needs `items`
//! or `Item` children, written out or made by `If`, `Else` and `For` in the list; with `Item`
//! children its `items` are ignored, and so is anything else written beside them.
//! Two constant options with the same value cannot be told apart by the bound value.

use views_expr::{Expr, Value};
use views_ir::{Diagnostic, Doc, Kind, Node, Severity};

use crate::icons;

/// Whether `If`, `Else` and `For` stand between a list and its items.
fn wraps_items(n: &Node) -> bool {
    matches!(n.tag.as_str(), "If" | "Else" | "For") && n.kind == Kind::Element
}

/// Whether list `n` is written with `Item`s: an `Item` child, or one inside `If`, `Else` and
/// `For` in it.
pub fn writes_items(doc: &Doc, n: &Node) -> bool {
    (n.children.iter())
        .filter_map(|k| doc.nodes.get(k))
        .any(|k| k.is("Item") || (wraps_items(k) && writes_items(doc, k)))
}

/// What is written beside the `Item`s of a list, which is not drawn: text that is not blank
/// and elements other than `Item`, `If`, `Else` and `For`.
fn beside_items(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    for k in n.children.iter().filter_map(|k| doc.nodes.get(k)) {
        if wraps_items(k) {
            beside_items(doc, k, out);
            continue;
        }
        let stray = match k.kind {
            Kind::Element => !k.is("Item"),
            Kind::Text => !k.text.trim().is_empty(),
            _ => true,
        };
        if stray {
            out.push(
                Diagnostic::new(
                    "invalid-child",
                    Severity::Warning,
                    "<List> with <Item> children draws only its items; this is not drawn",
                )
                .on(k)
                .hint("put it inside an <Item>"),
            );
        }
    }
}

pub(super) fn check(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    let written = writes_items(doc, n);
    if written {
        beside_items(doc, n, out);
    }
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

/// The choices whose bound value names an option by its value.
const CHOICES: [&str; 5] = [
    "CheckboxGroup",
    "RadioGroup",
    "Select",
    "ToggleGroup",
    "SegmentedControl",
];

/// Two written options of one choice with the same value (as text, as the renderer compares
/// them): the later one gets a `duplicate-key` warning. An option from an expression is not
/// compared.
pub(super) fn check_options(n: &Node, out: &mut Vec<Diagnostic>) {
    if !CHOICES.contains(&n.tag.as_str()) {
        return;
    }
    let Some(Ok(Expr::List(opts))) = n.bindings.get("options").map(|s| views_expr::parse(s)) else {
        return;
    };
    let mut seen: Vec<String> = vec![];
    for o in &opts {
        let written = match o {
            Expr::Lit(v) => Some(v),
            Expr::Record(fields) => {
                let field = |k: &str| fields.iter().find(|(f, _)| f == k).map(|(_, e)| e);
                match field("value").or_else(|| field("label")) {
                    Some(Expr::Lit(v)) => Some(v),
                    _ => None,
                }
            }
            _ => None,
        };
        let Some(v) = written.map(Value::to_text) else {
            continue;
        };
        if seen.contains(&v) {
            out.push(
                Diagnostic::new(
                    "duplicate-key",
                    Severity::Warning,
                    format!("two options of <{}> have the value \"{v}\"", n.tag),
                )
                .on(n)
                .hint("give each option its own value; the bound value cannot tell them apart"),
            );
        } else {
            seen.push(v);
        }
    }
}
