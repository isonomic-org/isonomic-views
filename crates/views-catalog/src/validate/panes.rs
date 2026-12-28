// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rules for sheets, splits and toggles: a sheet stands beside other overlays, never inside
//! one; a split has two or three panes; a toggle that shows only its icon has a label.

use views_ir::{Diagnostic, Doc, Node, Severity};

use super::inside;

/// The most panes a `Split` draws.
pub(crate) const MAX_PANES: usize = 3;

pub(super) fn check(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    match n.tag.as_str() {
        "Sheet" => nesting(doc, n, &["Dialog", "Sheet", "Popover"], out),
        "Dialog" => nesting(doc, n, &["Sheet"], out),
        "Split" => panes(doc, n, out),
        "Toggle" => toggle(n, out),
        _ => {}
    }
}

/// An overlay inside one of `outer`: it would never open.
fn nesting(doc: &Doc, n: &Node, outer: &[&str], out: &mut Vec<Diagnostic>) {
    let Some(o) = outer.iter().find(|t| inside(doc, n, t)) else {
        return;
    };
    out.push(
        Diagnostic::new(
            "misplaced",
            Severity::Error,
            format!("<{}> cannot be inside a <{o}>", n.tag),
        )
        .on(n)
        .hint("put the two side by side and open the second from an action"),
    );
}

fn panes(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    let panes: Vec<&Node> = n
        .children
        .iter()
        .filter_map(|k| doc.nodes.get(k))
        .filter(|k| k.is("SplitPane"))
        .collect();
    for extra in panes.iter().skip(MAX_PANES) {
        out.push(
            Diagnostic::new(
                "invalid-child",
                Severity::Error,
                format!("<Split> takes at most {MAX_PANES} <SplitPane>; this one is not drawn"),
            )
            .on(extra)
            .hint("put a second <Split> inside a pane to divide it again"),
        );
    }
    if panes.len() < 2 {
        out.push(
            Diagnostic::new(
                "invalid-child",
                Severity::Warning,
                "<Split> needs two or three <SplitPane> to divide",
            )
            .on(n)
            .hint("add a <SplitPane> for each part, or use <Row> or <Col>"),
        );
    }
}

fn toggle(n: &Node, out: &mut Vec<Diagnostic>) {
    let icon_only = n.has("iconOnly") || (n.has("icon") && !super::content::named(n));
    if icon_only && !super::content::named(n) {
        out.push(
            Diagnostic::new(
                "icon-button-without-label",
                Severity::Warning,
                "a toggle with only an icon has no name; a screen reader says just \"button\"",
            )
            .on(n)
            .hint("give it label=\"...\"; with iconOnly the label names it without showing"),
        );
    }
    if !n.has("icon") && !n.has("label") {
        out.push(
            Diagnostic::new(
                "missing-prop",
                Severity::Error,
                "<Toggle> needs label or icon",
            )
            .on(n)
            .hint("label: Text of the button, or its name when it shows only its icon."),
        );
    }
}
