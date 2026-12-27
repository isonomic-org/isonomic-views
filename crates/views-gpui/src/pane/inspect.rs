// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a host or a test can read from the pane about its last frame.

use views_ir::NodeId;

use super::ViewPane;

impl ViewPane {
    /// The text a node showed in the last frame.
    pub fn shown(&self, id: NodeId) -> Option<&str> {
        self.shown.get(&id).map(String::as_str)
    }

    /// The first node with this tag, in document order.
    pub fn find(&self, tag: &str) -> Option<NodeId> {
        let doc = self.artifact.doc();
        doc.preorder()
            .into_iter()
            .find(|id| doc.nodes[id].tag == tag)
    }

    #[doc(hidden)]
    /// The link inside a paragraph that the pointer is over, if any.
    pub fn hovered_link(&self) -> Option<NodeId> {
        self.link_hover.as_ref().map(|l| l.1)
    }

    #[doc(hidden)]
    /// How the link node `link` inside a paragraph is drawn now.
    pub fn link_look(&self, link: NodeId) -> crate::LinkLook {
        let on = |at: &Option<crate::inline::LinkAt>| at.as_ref().is_some_and(|a| a.1 == link);
        crate::LinkLook::of(on(&self.link_hover), on(&self.link_down))
    }

    #[doc(hidden)]
    /// How many clamped texts were cut to fit in the last paint, and how many the reader has
    /// opened.
    pub fn clamp_counts(&self) -> (usize, usize) {
        (self.cut.len(), self.expanded.len())
    }

    #[doc(hidden)]
    /// Number of live component-state entities.
    pub fn state_count(&self) -> usize {
        self.held.len()
    }

    /// The last frame ran out of its budget and skipped part of the view.
    pub fn truncated(&self) -> bool {
        self.truncated
    }

    #[doc(hidden)]
    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// Time the last frame spent building elements, in microseconds (layout and paint follow).
    pub fn build_us(&self) -> u64 {
        self.build_us
    }
}
