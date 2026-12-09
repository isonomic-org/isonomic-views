// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks for layout props: `Grid tracks` and the place of a `Sticky`.

use views_ir::{Doc, Kind, Node, NodeId};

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
