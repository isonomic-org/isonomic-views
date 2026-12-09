// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The parts a component draws in place of a plain text prop: a `Card`'s `Title` and a
//! `Stat`'s `Label`. Each holds text with inline tags; a prop stays plain text.

use views_ir::{Diagnostic, Doc, Node, Severity};

/// The part a component takes, and the prop the part takes the place of.
fn part_of(tag: &str) -> Option<(&'static str, &'static str)> {
    match tag {
        "Card" => Some(("Title", "title")),
        "Stat" => Some(("Label", "label")),
        _ => None,
    }
}

/// One part per component: a second is `invalid-child`. A prop the part takes the place of
/// is `ignored-prop`. A `Stat` needs its label as a prop or as a part.
pub(super) fn check(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    let Some((part, prop)) = part_of(&n.tag) else {
        return;
    };
    let parts: Vec<&Node> = n
        .children
        .iter()
        .filter_map(|k| doc.nodes.get(k))
        .filter(|k| k.is(part))
        .collect();
    for extra in parts.iter().skip(1) {
        out.push(
            Diagnostic::new(
                "invalid-child",
                Severity::Error,
                format!("<{}> takes one <{part}>; this one is ignored", n.tag),
            )
            .on(extra)
            .hint(format!("put all of the text in the first <{part}>")),
        );
    }
    if !parts.is_empty() && n.has(prop) {
        out.push(
            Diagnostic::new(
                "ignored-prop",
                Severity::Warning,
                format!("<{}> has a <{part}>, so its {prop} is ignored", n.tag),
            )
            .on(n)
            .hint(format!("remove {prop}, or the <{part}>")),
        );
    }
    if n.is("Stat") && parts.is_empty() && !n.has(prop) {
        out.push(
            Diagnostic::new(
                "missing-prop",
                Severity::Error,
                "<Stat> needs label, or a <Label> child",
            )
            .on(n)
            .hint("label: What the number is."),
        );
    }
}
