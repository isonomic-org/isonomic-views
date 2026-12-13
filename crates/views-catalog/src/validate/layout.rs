// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks for layout props: `Grid tracks`, the place of a `Sticky`, and `Tabs` whose tabs
//! share a value.

use views_ir::{Diagnostic, Doc, Kind, Node, NodeId, Severity};

use crate::{Utility, parse_class};

/// Whether a `Grid tracks` value is 1 to 6 known shares.
pub(super) fn good_tracks(v: &str) -> bool {
    let words: Vec<&str> = v.split_whitespace().collect();
    (1..=6).contains(&words.len()) && words.iter().all(|w| crate::components::TRACKS.contains(w))
}

/// The first child of `n` that is an element.
pub(super) fn first_element(doc: &Doc, n: &Node) -> Option<NodeId> {
    n.children
        .iter()
        .copied()
        .find(|k| doc.nodes.get(k).is_some_and(|k| k.kind == Kind::Element))
}

/// A `Grid` with `tracks` draws one cell per track, row by row: its `cols` and `min`, and a
/// `col-span-N` or `row-span-N` on a cell, have no effect there and are `ignored-prop`. A
/// literal `tracks` that is not a list of shares is a `bad-value`, and the grid falls back to
/// `cols` and `min`, so nothing is ignored then.
pub(super) fn check_grid(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    if !n.is("Grid") || !n.has("tracks") || n.prop("tracks").is_some_and(|v| !good_tracks(v)) {
        return;
    }
    let ignored = |what: &str| {
        Diagnostic::new(
            "ignored-prop",
            Severity::Warning,
            format!("<Grid tracks> sets the columns, so {what} is ignored"),
        )
    };
    for prop in ["cols", "min"] {
        if n.has(prop) {
            out.push(
                ignored(prop)
                    .on(n)
                    .hint(format!("remove {prop}, or tracks")),
            );
        }
    }
    for k in n.children.iter().filter_map(|k| doc.nodes.get(k)) {
        let (utils, _) = parse_class(k.prop("class").unwrap_or_default());
        if utils
            .iter()
            .any(|u| matches!(u, Utility::ColSpan(_) | Utility::RowSpan(_)))
        {
            let d = ignored("a span class on a cell");
            out.push(d.on(k).hint("remove the span, or tracks"));
        }
    }
}

/// An `Image` or a `Slot` with both `ratio` and `height`: the ratio sets the box, so the
/// height is `ignored-prop`.
pub(super) fn check_ratio(n: &Node, out: &mut Vec<Diagnostic>) {
    if (n.is("Image") || n.is("Slot")) && n.has("ratio") && n.has("height") {
        out.push(
            Diagnostic::new(
                "ignored-prop",
                Severity::Warning,
                format!("<{}> ratio sets the box, so height is ignored", n.tag),
            )
            .on(n)
            .hint("remove height, or ratio"),
        );
    }
}

/// Two `Tab`s of one `Tabs` with the same written value (its `value`, else its `label`): a
/// bound value cannot tell them apart, so the second can never be shown from state. The
/// later tab gets one `duplicate-key` warning. A value from an expression is not compared.
pub(super) fn check_tabs(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    if !n.is("Tabs") {
        return;
    }
    let mut seen: Vec<&str> = vec![];
    for tab in n.children.iter().filter_map(|k| doc.nodes.get(k)) {
        if !tab.is("Tab") || tab.bindings.contains_key("value") {
            continue;
        }
        let written = tab.prop("value").or_else(|| {
            (!tab.bindings.contains_key("label"))
                .then(|| tab.prop("label"))
                .flatten()
        });
        let Some(v) = written else { continue };
        if seen.contains(&v) {
            out.push(
                Diagnostic::new(
                    "duplicate-key",
                    Severity::Warning,
                    format!("two tabs have the value \"{v}\""),
                )
                .on(tab)
                .hint("give each Tab its own value; a bound value selects the first of them"),
            );
        } else {
            seen.push(v);
        }
    }
}
