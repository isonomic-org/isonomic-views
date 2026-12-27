// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where `Fact`, `Cite` and `Sources` may stand, and what a `Cite` points to.

use views_expr::{Expr, Value};
use views_ir::{Diagnostic, Doc, Node, Severity};

pub(super) fn check(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    match n.tag.as_str() {
        "Fact" if !in_facts(doc, n) => out.push(
            Diagnostic::new(
                "misplaced",
                Severity::Error,
                "<Fact> must be inside <Facts>",
            )
            .on(n)
            .hint("put the Fact rows inside one <Facts>"),
        ),
        "Cite" => cite(doc, n, out),
        "Sources" if first_sources(doc).is_some_and(|f| f != n.id) => out.push(
            Diagnostic::new(
                "misplaced",
                Severity::Warning,
                "a view has one <Sources>; this one is not drawn",
            )
            .on(n)
            .hint("put every source in the first <Sources>"),
        ),
        _ => {}
    }
}

/// Whether a `Fact` stands in a `Facts`, past `If`, `Else` and `For`.
fn in_facts(doc: &Doc, n: &Node) -> bool {
    let mut up = n.parent.and_then(|p| doc.nodes.get(&p));
    while let Some(p) = up {
        match p.tag.as_str() {
            "Facts" => return true,
            "If" | "Else" | "For" => up = p.parent.and_then(|q| doc.nodes.get(&q)),
            _ => return false,
        }
    }
    false
}

fn first_sources(doc: &Doc) -> Option<views_ir::NodeId> {
    (doc.preorder().into_iter()).find(|id| doc.nodes.get(id).is_some_and(|n| n.is("Sources")))
}

fn cite(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    let mut up = n.parent.and_then(|p| doc.nodes.get(&p));
    while let Some(a) = up.filter(|a| super::inline::is_inline(&a.tag)) {
        if a.is("Link") || a.is("Cite") {
            out.push(
                Diagnostic::new(
                    "invalid-child",
                    Severity::Error,
                    format!("a <Cite> cannot be inside a <{}>", a.tag),
                )
                .on(n)
                .hint("put the mark after the link or citation ends"),
            );
            return;
        }
        up = a.parent.and_then(|p| doc.nodes.get(&p));
    }
    // While the view streams in, its Sources may still be to come.
    let whole = doc.root_node().is_some_and(|r| r.complete);
    let Some(sources) = first_sources(doc).and_then(|id| doc.nodes.get(&id)) else {
        if !whole {
            return;
        }
        out.push(
            Diagnostic::new(
                "bad-value",
                Severity::Warning,
                "the view has no <Sources> for this <Cite>",
            )
            .on(n)
            .hint("add <Sources items={[{id, title, to}]} /> with the cited source"),
        );
        return;
    };
    // Only a source written as a constant, cited by a constant, is checked here.
    let Some(want) = n.prop("source").filter(|_| sources.complete) else {
        return;
    };
    let Some(Ok(Expr::List(items))) = sources.bindings.get("items").map(|s| views_expr::parse(s))
    else {
        return;
    };
    let ids: Vec<String> = (items.iter())
        .filter_map(|i| match i {
            Expr::Record(fields) => fields.iter().find(|(k, _)| k == "id").map(|(_, v)| v),
            _ => None,
        })
        .filter_map(|v| match v {
            Expr::Lit(Value::Str(s)) => Some(s.to_string()),
            Expr::Lit(Value::Num(x)) => Some(views_expr::fmt_num(*x)),
            _ => None,
        })
        .collect();
    if ids.len() == items.len() && !ids.iter().any(|i| i == want) {
        out.push(
            Diagnostic::new(
                "bad-value",
                Severity::Warning,
                format!("source: '{want}' is not an id in <Sources>"),
            )
            .on(n)
            .hint(format!("use one of: {}", ids.join(", "))),
        );
    }
}
