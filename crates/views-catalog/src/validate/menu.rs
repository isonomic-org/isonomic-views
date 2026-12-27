// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a `Menu` holds through `If`, `Else` and `For`: the children of a branch or a loop
//! that stands in a menu follow the menu's rule, so a `Button` there is an `invalid-child`
//! just as it is directly in the menu (or in the `MenuGroup` they stand in). Also how deep a
//! submenu stands, the key a `MenuItem` hint names, and the two parts of a `SplitButton`.

use views_ir::{Diagnostic, Doc, Kind, Node, Severity};

use crate::{Component, component};

/// The tags a menu's items may stand inside.
const THROUGH: [&str; 3] = ["If", "Else", "For"];

/// The `Menu` whose children rule holds for the children of `n`: `n` is an `If`, `Else` or
/// `For` inside a menu, through any number of such tags. None for any other node.
pub(super) fn rule(doc: &Doc, n: &Node) -> Option<&'static Component> {
    if !THROUGH.contains(&n.tag.as_str()) {
        return None;
    }
    let mut at = n.parent.and_then(|p| doc.nodes.get(&p));
    while let Some(p) = at {
        if p.tag == "Menu" || p.tag == "MenuGroup" {
            return component(&p.tag);
        }
        if !THROUGH.contains(&p.tag.as_str()) {
            return None;
        }
        at = p.parent.and_then(|p| doc.nodes.get(&p));
    }
    None
}

/// How many menus deep a submenu may stand; the renderer reads no deeper.
pub const MAX_MENU_DEPTH: usize = 3;

/// A `Menu` inside menus stands at most [`MAX_MENU_DEPTH`] menus deep, and a `MenuItem`'s
/// written `shortcut` names a key.
pub(super) fn check(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    if n.tag == "MenuItem"
        && let Some(k) = n.props.get("shortcut")
        && views_runtime::parse_key(k).is_none()
    {
        out.push(
            Diagnostic::new(
                "bad-value",
                Severity::Error,
                format!("shortcut: {k:?} names no key"),
            )
            .on(n)
            .hint("write it as onKey keys are written: ctrl+s, meta+shift+z, f2"),
        );
    }
    if n.tag == "SplitButton" {
        split(doc, n, out);
    }
    if n.tag != "Menu" {
        return;
    }
    let mut depth = 1;
    let mut at = n.parent.and_then(|p| doc.nodes.get(&p));
    while let Some(p) = at {
        match p.tag.as_str() {
            "Menu" | "ContextMenu" => depth += 1,
            t if THROUGH.contains(&t) || t == "MenuGroup" => {}
            _ => break,
        }
        at = p.parent.and_then(|p| doc.nodes.get(&p));
    }
    if depth > MAX_MENU_DEPTH {
        out.push(
            Diagnostic::new(
                "invalid-child",
                Severity::Error,
                format!("<Menu> stands {depth} menus deep; a submenu may be {MAX_MENU_DEPTH} deep at most"),
            )
            .on(n)
            .hint("move its items up into the menu around it"),
        );
    }
}

/// A `SplitButton` holds one `Button` and then one `Menu`, and nothing else.
fn split(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    let tags: Vec<&str> = n
        .children
        .iter()
        .filter_map(|k| doc.nodes.get(k))
        .filter(|k| k.kind == Kind::Element)
        .map(|k| k.tag.as_str())
        .collect();
    if tags != ["Button", "Menu"] {
        out.push(
            Diagnostic::new(
                "invalid-child",
                Severity::Error,
                "<SplitButton> holds one <Button> and then one <Menu>",
            )
            .on(n)
            .hint("put the main action's Button first and the Menu of the others after it"),
        );
    }
}
