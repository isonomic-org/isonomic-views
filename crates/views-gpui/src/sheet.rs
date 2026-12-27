// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Sheet`: a dialog that comes in from an edge of the pane. It is opened, closed and focused
//! as a `Dialog` is, from the same list of open dialogs, but the pane always draws it itself,
//! over its own bounds: a view never draws over the app. The picture viewer of a `Gallery`
//! is drawn the same way.

use ui::{AnyElement, Context, IntoElement, ParentElement, Pixels, Styled, Window, div, px};
use views_ir::NodeId;

use crate::{ViewPane, style};

/// Where an open dialog of the pane sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    Center,
    Start,
    End,
    Top,
    Bottom,
}

/// The side of a node with this tag: a `Sheet` at its `side` (default the end), anything
/// else in the middle.
pub(crate) fn side_of(tag: &str, side: Option<&str>) -> Side {
    if tag != "Sheet" {
        return Side::Center;
    }
    match side {
        Some("start") => Side::Start,
        Some("top") => Side::Top,
        Some("bottom") => Side::Bottom,
        _ => Side::End,
    }
}

/// The card of an open dialog, `size` across (or tall, for a sheet at the top or bottom):
/// a sheet runs the length of its edge and is square where it meets it.
pub(crate) fn shaped<E: Styled>(card: E, side: Side, size: Pixels, t: &style::Tokens) -> E {
    match side {
        Side::Center => card.rounded(t.radius_lg).w(size),
        Side::Start | Side::End => card.rounded(px(0.)).w(size).h_full(),
        Side::Top | Side::Bottom => card.rounded(px(0.)).w_full().h(size),
    }
}

/// The scrim under an open dialog, with its card placed at its side.
pub(crate) fn placed<E: Styled>(scrim: E, side: Side) -> E {
    match side {
        Side::Center => scrim.p_4().items_center().justify_center(),
        Side::Start => scrim.flex_row().items_stretch().justify_start(),
        Side::End => scrim.flex_row().items_stretch().justify_end(),
        Side::Top => scrim.flex_col().items_stretch().justify_start(),
        Side::Bottom => scrim.flex_col().items_stretch().justify_end(),
    }
}

impl ViewPane {
    /// Whether the pane draws this open dialog itself even when the window could: a `Sheet`
    /// or the viewer of a `Gallery`.
    pub(crate) fn pane_drawn(&self, id: NodeId) -> bool {
        self.rt
            .doc()
            .node(id)
            .is_some_and(|n| n.is("Sheet") || n.is("Gallery"))
    }

    /// A pane that is not contained: its root, with the sheets and viewers it has open over
    /// it. Unchanged while none is open.
    pub(crate) fn pane_overlays(
        &mut self,
        root: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !self.dialogs.iter().any(|d| self.pane_drawn(d.id)) {
            return root;
        }
        let layer = self.contained_dialogs(window, cx);
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .child(root)
            .children(layer)
            .into_any_element()
    }

    /// Closing an open dialog: its value goes back to closed. A gallery's viewer has no
    /// picture open; anything else is false.
    pub(crate) fn shut(
        &mut self,
        id: NodeId,
        frame: &views_runtime::Frame,
        cx: &mut Context<Self>,
    ) {
        if self.rt.doc().node(id).is_some_and(|n| n.is("Gallery")) {
            self.gallery_shut(id, frame, cx);
        } else {
            let _ = self
                .rt
                .write_bind(id, frame, views_expr::Value::Bool(false));
        }
    }
}
