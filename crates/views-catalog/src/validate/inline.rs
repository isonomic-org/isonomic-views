// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the inline tags may appear.

use views_ir::{Diagnostic, Doc, Node, Severity};

use crate::{Children, INLINE_TAGS, component};

pub(super) fn is_inline(tag: &str) -> bool {
    INLINE_TAGS.contains(&tag)
}

/// An inline tag styles text, so it belongs inside a component that takes inline children.
/// `Link` also stands alone. A parent that takes no elements at all already reports the
/// child, so only a container is reported here.
pub(super) fn check(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    if !is_inline(&n.tag) {
        return;
    }
    let parent = n.parent.and_then(|p| doc.nodes.get(&p));
    if n.is("Link") {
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
                break;
            }
            up = a.parent.and_then(|p| doc.nodes.get(&p));
        }
        return;
    }
    let in_container = parent
        .and_then(|p| component(&p.tag))
        .is_none_or(|c| matches!(c.children, Children::Any));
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
