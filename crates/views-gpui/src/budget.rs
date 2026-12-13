// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The budget of a frame: a count of elements and a clock, checked before each node. Past
//! either, the rest of the frame is an empty box per node, a notice says part of the view is
//! hidden, `truncated()` is true and the writer gets a `limit` warning on the node where the
//! cut fell. A cut frame keeps the component state of what it skipped, so text typed in a
//! row past the cut is still there when a later frame draws the row.

use std::collections::HashSet;
use std::time::Instant;
use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled, TestSupportExt,
    div,
};

use views_ir::{Diagnostic, Doc, NodeId, Severity};
use views_runtime::{Frame, Inst};

use crate::{ViewPane, pane::StateKey, style};

/// The notice at the top of a pane whose frame was cut, and its element ID.
pub(crate) const NOTICE: &str = "This view took too long to draw; part of it is hidden.";
pub(crate) const NOTICE_ID: &str = "budget-notice";

/// Measures render time against the per-frame budget. Tests inject a fake.
pub trait FrameClock {
    fn start(&mut self);
    fn elapsed_us(&self) -> u64;
}

pub(crate) struct RealClock(pub(crate) Option<Instant>);

impl FrameClock for RealClock {
    fn start(&mut self) {
        self.0 = Some(Instant::now());
    }

    fn elapsed_us(&self) -> u64 {
        self.0.map_or(0, |t| t.elapsed().as_micros() as u64)
    }
}

/// The lists a frame reached, each a list node and the instance it was drawn in, and the
/// instances of the rows they hold, whether the budget let a row be drawn or not.
#[derive(Default)]
pub(crate) struct Rows {
    lists: HashSet<StateKey>,
    rows: HashSet<Inst>,
}

impl Rows {
    /// The list `id`, drawn in `frame`, holds the rows `frames`.
    pub(crate) fn note(&mut self, id: NodeId, frame: &Frame, frames: &[Frame]) {
        self.lists.insert((id, frame.inst.clone()));
        self.rows.extend(frames.iter().map(|f| f.inst.clone()));
    }

    /// Whether the instance `k` lies in a row that a list this frame reached no longer
    /// holds: at some depth a list around the node was reached in the instance above and
    /// the row at that depth is not among its rows. A row of a list the frame never reached
    /// (a cut fell before it) is not known to be gone.
    fn gone(&self, doc: &Doc, k: &StateKey) -> bool {
        let around: Vec<NodeId> =
            std::iter::successors(doc.node(k.0).and_then(|n| n.parent), |p| {
                doc.node(*p).and_then(|n| n.parent)
            })
            .collect();
        let inst = &k.1.0;
        (1..=inst.len()).any(|depth| {
            let (above, row) = (
                Inst(inst[..depth - 1].to_vec()),
                Inst(inst[..depth].to_vec()),
            );
            let reached = (around.iter()).any(|a| self.lists.contains(&(*a, above.clone())));
            reached && !self.rows.contains(&row)
        })
    }
}

/// What the last frame cost against its budget, for a host that holds its own share of a
/// frame. Building elements is measured; layout and paint come after it. Fields may be added.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct FrameReport {
    /// Time spent building the pane's elements, in microseconds.
    pub build_us: u64,
    /// The time budget it was held to (`Limits::max_render_us`).
    pub budget_us: u64,
    /// Elements built in the pane's own view (a dialog or popover counts its own).
    pub elements: usize,
    /// The element budget (`Limits::max_render_elements`).
    pub budget_elements: usize,
    /// The frame ran out of its budget and skipped part of the view.
    pub truncated: bool,
}

/// Where the last frame was cut: the first node it skipped, and whether the count of
/// elements (rather than the clock) ran out.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cut {
    pub node: NodeId,
    pub by_count: bool,
}

impl ViewPane {
    /// What the last frame cost against its budget.
    pub fn frame_report(&self) -> FrameReport {
        let limits = self.rt.limits();
        FrameReport {
            build_us: self.build_us,
            budget_us: limits.max_render_us,
            elements: self.frame_elements,
            budget_elements: limits.max_render_elements,
            truncated: self.truncated,
        }
    }

    /// Start the budget of a surface: its clock and its count of elements.
    pub(crate) fn start_budget(&mut self) {
        self.clock.start();
        self.built = 0;
    }

    /// Count `id` as one more element; true when the surface has built as many as it may, or
    /// ran out of time. The first node skipped in a frame is where the cut fell.
    pub(crate) fn over_budget(&mut self, id: NodeId) -> bool {
        self.built += 1;
        let limits = self.rt.limits();
        let by_count = self.built > limits.max_render_elements;
        if !by_count && self.clock.elapsed_us() <= limits.max_render_us {
            return false;
        }
        self.truncated = true;
        self.cut_at.get_or_insert(Cut { node: id, by_count });
        true
    }

    /// After a frame: drop the state of nodes no longer in the view and of loop rows that
    /// were not drawn. A cut frame did not draw every row, so it drops only the state of rows
    /// a list it reached no longer holds; the rows past the cut keep theirs, and a whole
    /// frame after it drops the rest. Warnings of the rows a cut frame skipped stay the same
    /// way.
    pub(crate) fn keep_held(&mut self) {
        let doc = self.rt.doc();
        let cut = self.truncated;
        let (seen, dialogs, popovers, rows) =
            (&self.seen, &self.dialogs, &self.popovers, &self.rows);
        let hidden = &self.hidden_tabs;
        let live = |k: &StateKey| {
            doc.nodes.contains_key(&k.0)
                && !in_hidden_tab(doc, hidden, k)
                && (k.1.0.is_empty()
                    || seen.contains(k)
                    || dialogs.iter().any(|d| d.seen.contains(k))
                    || popovers.values().any(|p| p.contains(k))
                    || (cut && !rows.gone(doc, k)))
        };
        self.held.retain(|k, _| live(k));
        self.visits.retain(live);
        self.markdown.retain(|k, _| live(k));
        let keep = |id: NodeId, inst: &Inst| live(&(id, inst.clone()));
        match cut {
            true => self.rt.keep_text_images_after_cut(keep),
            false => self.rt.keep_text_images(keep),
        }
    }

    /// The notice of a cut frame, in the warning tone.
    pub(crate) fn budget_notice(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let theme = style::tokens(cx);
        self.truncated.then(|| {
            (div().id(NOTICE_ID).px_2().py_1().text_xs())
                .text_color(theme.warning)
                .child(NOTICE)
                .test_support()
                .into_any_element()
        })
    }

    /// The writer's warning for the last frame, when it was cut: on the first node skipped.
    pub(crate) fn cut_diagnostic(&self) -> Option<Diagnostic> {
        let cut = self.cut_at.filter(|_| self.truncated)?;
        let limits = self.rt.limits();
        let why = match cut.by_count {
            true => format!(
                "the view built more than {} elements",
                limits.max_render_elements
            ),
            false => format!(
                "drawing took longer than {} ms",
                views_expr::fmt_num(limits.max_render_us as f64 / 1000.0)
            ),
        };
        let mut d = Diagnostic::new(
            "limit",
            Severity::Warning,
            format!("{why}, so this node and the rest of the view are hidden"),
        )
        .hint("draw less at once: show a page of a long list, filter it, or split the view")
        .with_limit(views_ir::LimitKind::Render);
        if let Some(n) = self.rt.doc().node(cut.node) {
            d = d.on(n);
        }
        Some(d)
    }
}

/// Whether `k` is inside a tab not shown in this frame (of the same loop instance, or an
/// outer one): its panel is not built, so it keeps no state.
fn in_hidden_tab(doc: &Doc, hidden: &[StateKey], k: &StateKey) -> bool {
    if hidden.is_empty() {
        return false;
    }
    let mut at = Some(k.0);
    while let Some(id) = at {
        if hidden
            .iter()
            .any(|(t, inst)| *t == id && k.1.0.starts_with(&inst.0))
        {
            return true;
        }
        at = doc.nodes.get(&id).and_then(|n| n.parent);
    }
    false
}
