// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The budget of a frame: a count of elements and a clock, checked before each node. Past
//! either, the rest of the frame is an empty box per node, a notice says part of the view is
//! hidden, `truncated()` is true and the writer gets a `limit` warning on the node where the
//! cut fell. A cut frame keeps the component state of what it skipped, so text typed in a
//! row past the cut is still there when a later frame draws the row.

use std::time::Instant;

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled, TestSupportExt,
    div,
};
use views_ir::{Diagnostic, NodeId, Severity};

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

/// Where the last frame was cut: the first node it skipped, and whether the count of
/// elements (rather than the clock) ran out.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cut {
    pub node: NodeId,
    pub by_count: bool,
}

impl ViewPane {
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
    /// were not drawn. A cut frame did not draw every row, so it drops no loop row's state:
    /// a whole frame after it does.
    pub(crate) fn keep_held(&mut self) {
        let doc = self.rt.doc();
        let cut = self.truncated;
        let (seen, dialogs, popovers) = (&self.seen, &self.dialogs, &self.popovers);
        let live = |k: &StateKey| {
            doc.nodes.contains_key(&k.0)
                && (k.1.0.is_empty()
                    || cut
                    || seen.contains(k)
                    || dialogs.iter().any(|d| d.seen.contains(k))
                    || popovers.values().any(|p| p.contains(k)))
        };
        self.held.retain(|k, _| live(k));
        self.markdown.retain(|k, _| live(k));
        // Warnings of rows a cut frame skipped stay until a whole frame checks them again.
        if !cut {
            self.rt
                .keep_text_images(|id, inst| live(&(id, inst.clone())));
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
        .hint("draw less at once: show a page of a long list, filter it, or split the view");
        if let Some(n) = self.rt.doc().node(cut.node) {
            d = d.on(n);
        }
        Some(d)
    }
}
