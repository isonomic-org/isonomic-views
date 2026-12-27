// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A `For` without `key` over a list worked out from state (sorted, filtered, sliced): its
//! rows hold their state by position, so a control that keeps what the reader typed or
//! chose would hand it to another row when the order changes. A stored list, a literal list
//! or rows with no such control need no key; nor does a bound input, whose value is state.

use views_expr::Expr;
use views_ir::{Diagnostic, Doc, Node, Severity};

use crate::{Category, component};

/// Tags outside the input category whose component keeps state of its own.
const STATEFUL: [&str; 6] = [
    "Tabs",
    "Accordion",
    "Dialog",
    "Sheet",
    "Carousel",
    "Gallery",
];

/// Tags in the input category that keep nothing a reader typed or chose: a press runs its
/// actions and is gone.
const PRESSED: [&str; 4] = ["Button", "Menu", "MenuItem", "Form"];

pub(super) fn check(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    if n.has("key") {
        return;
    }
    let Some(Ok(each)) = n.bindings.get("each").map(|s| views_expr::parse(s)) else {
        return;
    };
    if each.as_path().is_some() || matches!(each, Expr::List(_) | Expr::Lit(_)) {
        return;
    }
    if !holds_state(doc, n) {
        return;
    }
    let item = n.prop("as").unwrap_or("item");
    out.push(
        Diagnostic::new(
            "unkeyed-list",
            Severity::Warning,
            "<For> over a worked-out list has no key: a row's state stays at its place when the order changes",
        )
        .on(n)
        .hint(format!(
            "add key={{{item}.id}} so each row keeps its state when the list changes order"
        )),
    );
}

/// Whether a node under `n` keeps state of its own: an input with no `bind` that is not in
/// [`PRESSED`], or a component in [`STATEFUL`].
fn holds_state(doc: &Doc, n: &Node) -> bool {
    n.children.iter().filter_map(|c| doc.nodes.get(c)).any(|c| {
        let input = component(&c.tag).is_some_and(|k| k.category == Category::Input);
        (input && !c.has("bind") && !PRESSED.contains(&c.tag.as_str()))
            || STATEFUL.contains(&c.tag.as_str())
            || holds_state(doc, c)
    })
}
