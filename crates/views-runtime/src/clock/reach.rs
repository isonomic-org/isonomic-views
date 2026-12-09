// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Whether a timer named in the last frame is still shown at the start of this one, and
//! where it stands in the document.
//!
//! The renderer names timers while it walks the tree, after [`Runtime::tick`] has run the
//! ones that are due. A press between two frames can hide a timer's branch or take its row
//! out of a list; the tick checks the way down to each due timer again with this frame's
//! state, so such a timer does not run once more.

use views_ir::{Kind, NodeId};

use crate::{Chain, Frame, Runtime};

/// Where a timer that is still shown stands.
pub(super) struct Reached {
    /// The frame it is shown in now: the row of each `For` around it as the list stands.
    pub frame: Frame,
    /// Its place in document order: the position of each node on the way down among its
    /// siblings, with the row of each `For` before the position inside it.
    pub order: Vec<u64>,
}

impl Runtime {
    /// The way down from the root to timer `id`, last named in `last`, walked with this
    /// frame's state: every `If` and `Else` on it must show and every `For` must still hold
    /// the row. Nothing when it is hidden or no longer in the document. Inside a `Table`
    /// the rows are the renderer's (it sorts and pages them), so from there on the timer
    /// keeps the frame it was named in.
    pub(super) fn reach(&self, id: NodeId, last: &Frame) -> Option<Reached> {
        let mut path: Vec<NodeId> = self.doc.ancestors(id).map(|n| n.id).collect();
        path.reverse();
        path.push(id);
        if path.first() != self.doc.root.as_ref() {
            return None;
        }
        let mut frame = Frame::root();
        let mut order = Vec::with_capacity(path.len());
        let mut known = true;
        for pair in path.windows(2) {
            let (parent, child) = (pair[0], pair[1]);
            let p = self.doc.nodes.get(&parent)?;
            let at = p.children.iter().position(|c| *c == child)?;
            if known && p.kind == Kind::Element {
                match p.tag.as_str() {
                    "For" => {
                        let want = *last.inst.0.get(frame.inst.0.len())?;
                        let (row, f) = self
                            .for_frames(parent, &frame)
                            .into_iter()
                            .enumerate()
                            .find(|(_, f)| f.inst.0.last() == Some(&want))?;
                        order.push(row as u64);
                        frame = f;
                    }
                    "Table" => known = false,
                    _ => {}
                }
            }
            order.push(at as u64);
            if known {
                // The chain of `If` and `Else` runs over the siblings before it, as in a walk.
                let mut chain = Chain::default();
                for &sib in &p.children[..at] {
                    self.branch(sib, &frame, &mut chain);
                }
                if self.branch(child, &frame, &mut chain) == Some(false) {
                    return None;
                }
            }
        }
        if !known || frame.inst != last.inst {
            frame = last.clone();
        }
        Some(Reached { frame, order })
    }
}
