// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Content rules, all warnings so the view is still drawn: a button that shows only an icon and
//! has no name, a heading that skips a level, and a password kept in state other viewers share,
//! which every check gives; and a field with no label, which only [`crate::content_rules`]
//! gives, as many views name a field by its placeholder alone. Each says what a screen reader
//! would read without the fix.

use views_ir::{Diagnostic, Doc, Kind, Node, Severity};

use crate::component;

/// Whether `label` names the element: a formula, or a literal that is not blank. A blank
/// literal names nothing, so a screen reader still says just "button".
pub(crate) fn named(n: &Node) -> bool {
    n.binding("label").is_some() || n.prop("label").is_some_and(|l| !l.trim().is_empty())
}

/// The rules on one element; `fields`: the field-label rule too.
pub(crate) fn check(doc: &Doc, n: &Node, fields: bool, out: &mut Vec<Diagnostic>) {
    if n.tag == "Button"
        && n.has("icon")
        && !named(n)
        && !has_text(doc, n)
        && !in_tooltip(doc, n)
    {
        out.push(
            Diagnostic::new(
                "icon-button-without-label",
                Severity::Warning,
                "a button with only an icon has no name; a screen reader says just \"button\"",
            )
            .on(n)
            .hint("give it label=\"...\", put a word in it, or wrap it in <Tooltip text=\"...\">"),
        );
    }
    let labelled = component(&n.tag).and_then(|c| c.prop("label")).is_some();
    if fields
        && labelled
        && views_runtime::FORM_FIELDS.contains(&n.tag.as_str())
        && !n.has("label")
        && !in_tooltip(doc, n)
    {
        out.push(
            Diagnostic::new(
                "field-without-label",
                Severity::Warning,
                format!(
                    "<{}> has no label; a screen reader names it only by its kind",
                    n.tag
                ),
            )
            .on(n)
            .hint("give it label=\"...\"; a placeholder is not a label"),
        );
    }
    if n.tag == "TextField"
        && n.prop("type") == Some("password")
        && n.binding("bind").is_some_and(|b| {
            let b = b.trim();
            b == "shared" || b.starts_with("shared.") || b.starts_with("shared[")
        })
    {
        out.push(
            Diagnostic::new(
                "secret-in-shared",
                Severity::Warning,
                "a password bound to shared state is seen by everyone who shares the view",
            )
            .on(n)
            .hint("bind it to local state, as bind={local.password}"),
        );
    }
}

/// Headings in document order, through `If` and `For`: one whose written level is more than
/// one below the heading before it skips a level. A level from a formula is not known, so the
/// next heading is not compared with it.
pub(crate) fn headings(doc: &Doc, out: &mut Vec<Diagnostic>) {
    let mut last: Option<u8> = None;
    for id in doc.preorder() {
        let n = &doc.nodes[&id];
        if !n.is("Heading") {
            continue;
        }
        let level = match (n.props.get("level"), n.bindings.get("level")) {
            (None, None) => Some(2),
            _ => super::limits::written(n, "level").map(|v| super::heading_level(Some(v))),
        };
        if let (Some(before), Some(now)) = (last, level)
            && now > before + 1
        {
            out.push(
                Diagnostic::new(
                    "heading-skip",
                    Severity::Warning,
                    format!(
                        "a level {now} heading follows a level {before} heading; a reader moving by headings misses a level"
                    ),
                )
                .on(n)
                .hint(format!("use level={{{}}}", before + 1)),
            );
        }
        last = level;
    }
}

/// Whether `n` holds text or a formula anywhere inside it.
fn has_text(doc: &Doc, n: &Node) -> bool {
    n.children
        .iter()
        .filter_map(|k| doc.node(*k))
        .any(|k| match k.kind {
            Kind::Text => !k.text.trim().is_empty(),
            Kind::Expr => true,
            _ => has_text(doc, k),
        })
}

fn in_tooltip(doc: &Doc, n: &Node) -> bool {
    std::iter::successors(n.parent.and_then(|p| doc.node(p)), |p| {
        p.parent.and_then(|q| doc.node(q))
    })
    .any(|p| p.is("Tooltip"))
}
