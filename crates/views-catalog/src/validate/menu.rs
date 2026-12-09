// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a `Menu` holds through `If`, `Else` and `For`: the children of a branch or a loop
//! that stands in a menu follow the menu's rule, so a `Button` there is an `invalid-child`
//! just as it is directly in the menu.

use views_ir::{Doc, Node};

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
        if p.tag == "Menu" {
            return component("Menu");
        }
        if !THROUGH.contains(&p.tag.as_str()) {
            return None;
        }
        at = p.parent.and_then(|p| doc.nodes.get(&p));
    }
    None
}
