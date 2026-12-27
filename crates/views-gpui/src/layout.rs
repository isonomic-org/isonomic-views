// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout containers whose shape depends on measured widths or on their children's
//! classes: `Grid` (columns by width, a least column width, unequal tracks), `Stack`
//! (children over each other) and `ScrollArea` (direction, a growing height, a `Sticky`
//! first child). The pane's own width, which the responsive prefixes read, is measured here
//! too.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, canvas,
    component::{h_flex, v_flex},
    div, px,
};
use views_catalog::{Utility, parse_class};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, pane::StateKey, style};

/// Widths measured in the last paint: the pane's under `None`, and those of the containers
/// that asked, by node instance.
pub(crate) type Widths = Rc<RefCell<HashMap<Option<StateKey>, f32>>>;

/// Columns a grid has when `cols` is not given.
const DEFAULT_COLS: f64 = 2.0;
/// The most columns a grid has.
const MAX_COLS: f64 = 6.0;

impl ViewPane {
    /// An invisible element that fills its parent (which must be `relative`) and records the
    /// parent's width under `at`. When the width changed, the pane draws again.
    pub(crate) fn measure(&self, at: Option<StateKey>, cx: &mut Context<Self>) -> AnyElement {
        let widths = self.widths.clone();
        let pane = cx.entity_id();
        canvas(
            move |bounds, _, cx| {
                let w = bounds.size.width.as_f32();
                let old = widths.borrow_mut().insert(at, w);
                if old.is_none_or(|o| (o - w).abs() >= 0.5) {
                    cx.notify(pane);
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()
    }

    /// The width the last paint measured under `at`, or the pane's.
    pub(crate) fn width_of(&self, at: &Option<StateKey>) -> f32 {
        self.widths.borrow().get(at).copied().unwrap_or(self.width)
    }

    pub(crate) fn grid_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        class: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let kids = self.kids(id, frame, window, cx);
        let gap = style::step(3);
        if let Some(shares) = self.s(id, "tracks", frame).and_then(|t| tracks(&t)) {
            return tracks_el(&shares, kids, gap, class, self.in_row, cx);
        }
        let min = (self.s(id, "min", frame))
            .and_then(|m| m.parse::<u16>().ok())
            .filter(|m| views_catalog::SIZES.contains(m));
        let cols = views_catalog::at_width(&self.rt.eval(id, "cols", frame), self.width);
        let cols = match (cols.as_num(), min) {
            (Some(n), _) => n,
            (None, Some(_)) => MAX_COLS,
            (None, None) => DEFAULT_COLS,
        };
        let mut cols =
            if cols.is_finite() { cols } else { DEFAULT_COLS }.clamp(1.0, MAX_COLS) as u16;
        let mut e = div().relative().grid().gap(gap).w_full();
        if let Some(m) = min {
            let at = Some(self.key(id, frame));
            let w = self.width_of(&at);
            let col = style::size(m).as_f32() + gap.as_f32();
            cols = cols.min((((w + gap.as_f32()) / col).floor() as u16).max(1));
            e = e.child(self.measure(at, cx));
        }
        let e = self.classed(e.grid_cols(cols), class, cx).children(kids);
        self.hovered(e, id, frame, cx)
    }

    pub(crate) fn stack_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        class: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ids = (self.rt.doc().node(id))
            .map(|n| n.children.clone())
            .unwrap_or_default();
        let mut kids = Vec::new();
        self.children_into(&ids, frame, window, cx, &mut kids);
        let mut kids = kids.into_iter();
        // A row, so the first child keeps its own width unless it asks for the stack's.
        let mut body = div().relative().flex().items_start();
        if let Some((k, base)) = kids.next() {
            // The stack is as wide as its container, unless its first child sets a width.
            let sized = (self.class(k).as_deref().map(parse_class))
                .is_some_and(|(u, _)| u.iter().any(|u| matches!(u, Utility::W(_))));
            if !sized {
                body = body.w_full();
            }
            body = body.child(base);
        }
        for (k, el) in kids {
            let place = self
                .class(k)
                .as_deref()
                .map(parse_class)
                .and_then(|(u, _)| {
                    u.into_iter().rev().find_map(|u| match u {
                        Utility::Place(p) => Some(p),
                        _ => None,
                    })
                });
            body = body.child(placed(place.unwrap_or("top-start"), el));
        }
        // The stack is no wider than its box, so a sized first child sets its size.
        self.classed(h_flex().items_start(), class, cx)
            .child(body)
            .into_any_element()
    }

    pub(crate) fn scroll_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        class: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ids = (self.rt.doc().node(id))
            .map(|n| n.children.clone())
            .unwrap_or_default();
        let mut kids = Vec::new();
        self.children_into(&ids, frame, window, cx, &mut kids);
        let sticky = kids
            .first()
            .is_some_and(|(k, _)| self.rt.doc().node(*k).is_some_and(|n| n.is("Sticky")));
        let mut kids: Vec<AnyElement> = kids.into_iter().map(|(_, e)| e).collect();
        let head = if sticky { Some(kids.remove(0)) } else { None };
        // A `max-h-N` with no `height` lets the area grow with its content up to that cap.
        let capped = parse_class(class.unwrap_or_default())
            .0
            .iter()
            .any(|u| matches!(u, Utility::MaxH(_)));
        let direction = self.s(id, "direction", frame);
        // Sideways only, with no `height`, the area is as tall as its content.
        let sideways = direction.as_deref() == Some("horizontal");
        let height = match self.s(id, "height", frame) {
            None if capped || sideways => None,
            h => Some(px(views_catalog::size_px(h.as_deref().unwrap_or("md")))),
        };
        let content = match direction.as_deref() {
            Some("horizontal" | "both") => v_flex().flex_none().gap_2().children(kids),
            _ => v_flex().w_full().gap_2().children(kids),
        };
        // Sideways the content sits in a row, so it keeps its own width and can overflow.
        let eid = self.eid(id, frame);
        let area = div().id(eid.clone()).w_full();
        let area = match direction.as_deref() {
            Some("horizontal") => area.flex().items_start().overflow_x_scroll().child(content),
            Some("both") => area.flex().items_start().overflow_scroll().child(content),
            _ => {
                let h = crate::scroll_keys::handle(&eid, window, cx);
                self.stops.areas.push((id, h.clone()));
                crate::scroll_keys::chained(area.overflow_y_scroll(), content, h, cx)
            }
        };
        let mut outer = v_flex().w_full();
        if let Some(h) = height {
            outer = outer.h(h);
        }
        let outer = self.classed(outer, class, cx);
        match head {
            Some(head) => outer.child(head).child(area.flex_shrink(1.).min_h_0()),
            None => outer.child(area.flex_shrink(1.).min_h_0()),
        }
        .into_any_element()
    }
}

/// The shares of a `tracks` value, if every word is one.
fn tracks(v: &str) -> Option<Vec<f32>> {
    let shares: Option<Vec<f32>> = v
        .split_whitespace()
        .map(|w| {
            views_catalog::TRACKS
                .iter()
                .position(|t| t == &w)
                .map(|i| (i + 1) as f32)
        })
        .collect();
    shares.filter(|s| (1..=MAX_COLS as usize).contains(&s.len()))
}

/// Children in rows of `shares.len()` cells, each cell as wide as its share of the row.
fn tracks_el(
    shares: &[f32],
    kids: Vec<AnyElement>,
    gap: ui::Pixels,
    class: Option<&str>,
    in_row: bool,
    cx: &mut Context<ViewPane>,
) -> AnyElement {
    let mut rows = Vec::new();
    let mut kids = kids.into_iter().peekable();
    while kids.peek().is_some() {
        let mut row = h_flex().w_full().gap(gap).items_stretch();
        for share in shares {
            let mut cell = div().min_w_0().flex_basis(px(0.));
            cell.style().flex_grow = Some(*share);
            if let Some(k) = kids.next() {
                cell = cell.child(k);
            }
            row = row.child(cell);
        }
        rows.push(row);
    }
    style::hold(style::apply(v_flex().w_full().gap(gap), class, cx), in_row)
        .children(rows)
        .into_any_element()
}

/// A later child of a `Stack`, laid over the first at `place`.
fn placed(place: &str, el: AnyElement) -> AnyElement {
    let (v, h) = place.split_once('-').unwrap_or((place, place));
    let over = h_flex().absolute().top_0().left_0().size_full();
    let over = match v {
        "center" => over.items_center(),
        "bottom" => over.items_end(),
        _ => over.items_start(),
    };
    let over = match h {
        "center" => over.justify_center(),
        "end" => over.justify_end(),
        _ => over.justify_start(),
    };
    // The child takes the pointer from what is under it; the rest of the overlay does not.
    over.child(div().occlude().child(el)).into_any_element()
}
