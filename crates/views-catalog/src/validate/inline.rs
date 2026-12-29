// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the inline tags may appear.

use views_ir::{Diagnostic, Doc, Kind, Node, Severity};

use crate::{Children, INLINE_ATOMS, INLINE_TAGS, STYLE_TAGS, component};

pub(super) fn is_inline(tag: &str) -> bool {
    INLINE_TAGS.contains(&tag)
}

/// Whether a tag may stand in a sentence: an inline tag, or a piece such as a formula.
pub(super) fn in_sentence(tag: &str) -> bool {
    is_inline(tag) || INLINE_ATOMS.contains(&tag)
}

pub(super) fn is_style(tag: &str) -> bool {
    STYLE_TAGS.contains(&tag)
}

/// An inline tag styles text, so it belongs inside a component that takes inline children.
/// `Link` also stands alone, but not inside another link, nor inside a label that takes
/// style tags only. A parent that takes no elements at all already reports the child, so
/// only a container is reported here. A table `Column` whose children are all text and
/// inline tags is one paragraph per cell, and such a `Callout` is one paragraph, so they
/// take them too. A list's `Item` always draws its text and inline tags as a paragraph.
pub(super) fn check(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    if !is_inline(&n.tag) {
        return;
    }
    let parent = n.parent.and_then(|p| doc.nodes.get(&p));
    if n.is("Link") {
        super::link_text::check(doc, n, out);
        let mut up = parent;
        while let Some(a) = up.filter(|a| is_inline(&a.tag)) {
            if a.is("Link") {
                out.push(
                    Diagnostic::new(
                        "invalid-child",
                        Severity::Error,
                        "a <Link> cannot be inside another <Link>",
                    )
                    .on(n)
                    .hint("end the outer link before this one starts"),
                );
                return;
            }
            up = a.parent.and_then(|p| doc.nodes.get(&p));
        }
        // A link right inside a label is reported with the label's other children.
        let label = up
            .filter(|a| Some(a.id) != n.parent)
            .and_then(|a| component(&a.tag))
            .filter(|c| c.children == Children::Styled);
        if let Some(c) = label {
            out.push(
                Diagnostic::new(
                    "invalid-child",
                    Severity::Error,
                    format!("<{}> takes no <Link>; its text is one label", c.tag),
                )
                .on(n)
                .hint("keep the text and drop the <Link>"),
            );
        }
        return;
    }
    let in_container = parent.is_none_or(|p| {
        component(&p.tag).is_none_or(|c| matches!(c.children, Children::Any))
            && !p.is("Item")
            && !((p.is("Column") || p.is("Callout")) && all_inline(doc, p))
    });
    if in_container {
        out.push(
            Diagnostic::new(
                "misplaced",
                Severity::Error,
                format!("<{}> styles text, so it goes inside <Text>", n.tag),
            )
            .on(n)
            .hint(format!("<Text><{0}>...</{0}></Text>", n.tag)),
        );
    }
}

/// Whether every child of `n` is text, an expression or an inline tag.
pub(crate) fn all_inline(doc: &Doc, n: &Node) -> bool {
    n.children
        .iter()
        .filter_map(|k| doc.nodes.get(k))
        .all(|k| k.kind != Kind::Element || is_inline(&k.tag))
}
