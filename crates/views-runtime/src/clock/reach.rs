// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Whether a timer named in the last frame is still shown at the start of this one, and
//! where it stands in the document.
//!
//! The renderer names timers while it walks the tree, after [`Runtime::tick`] has run the
//! ones that are due. A press between two frames can hide a timer's branch or take its row
//! out of a list; the tick checks the way down to each due timer again with this frame's
//! state, so such a timer does not run once more.

use std::collections::HashMap;

use views_ir::{Kind, NodeId};

use crate::{Chain, Frame, Inst, Runtime};

/// The rows of each `For` and `Table` worked out while the state stays as it is, by node and
/// the instance of the frame around it, so several due timers in one list walk it once.
/// Clear it when state may have changed.
pub(super) type Rows = HashMap<(NodeId, Inst), Vec<Frame>>;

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
    /// frame's state: every `If` and `Else` on it must show, and every `For` and `Table`
    /// must still hold the row. Nothing when it is hidden or no longer in the document. The
    /// rows of a `Table` count in the order of `rows`: the renderer sorts and pages them, so
    /// a row on another page is only known to be hidden once a walk leaves it out.
    pub(super) fn reach(&self, id: NodeId, last: &Frame, rows: &mut Rows) -> Option<Reached> {
        let mut path: Vec<NodeId> = self.doc.ancestors(id).map(|n| n.id).collect();
        path.reverse();
        path.push(id);
        if path.first() != self.doc.root.as_ref() {
            return None;
        }
        let mut frame = Frame::root();
        let mut order = Vec::with_capacity(path.len());
        for pair in path.windows(2) {
            let (parent, child) = (pair[0], pair[1]);
            let p = self.doc.nodes.get(&parent)?;
            let at = p.children.iter().position(|c| *c == child)?;
            let listed = match (p.kind, p.tag.as_str()) {
                (Kind::Element, "For") => Some(false),
                (Kind::Element, "Table") => Some(true),
                _ => None,
            };
            // A part of a `Table` drawn outside its rows (none today) keeps the frame around.
            let want = last.inst.0.get(frame.inst.0.len()).copied();
            if let Some(table) = listed
                && (!table || want.is_some())
            {
                let want = want?;
                let all = rows
                    .entry((parent, frame.inst.clone()))
                    .or_insert_with(|| match table {
                        true => self.row_frames(parent, &frame),
                        false => self.for_frames(parent, &frame),
                    });
                let (row, f) = all
                    .iter()
                    .enumerate()
                    .find(|(_, f)| f.inst.0.last() == Some(&want))?;
                order.push(row as u64);
                frame = f.clone();
            }
            order.push(at as u64);
            // The chain of `If` and `Else` runs over the siblings before it, as in a walk.
            let mut chain = Chain::default();
            for &sib in &p.children[..at] {
                self.branch(sib, &frame, &mut chain);
            }
            if self.branch(child, &frame, &mut chain) == Some(false) {
                return None;
            }
        }
        if frame.inst != last.inst {
            frame = last.clone();
        }
        Some(Reached { frame, order })
    }
}
