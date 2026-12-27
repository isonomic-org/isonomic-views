// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Split`: two or three `SplitPane` side by side (or one above the other) with a divider
//! between each pair. A divider is a separator whose value is where it stands, in percent of
//! the split; the pointer drags it and the arrow keys move it once it has the focus. Sizes
//! live in percent, in the bound list if there is one and in the split's state otherwise.

use std::{cell::Cell, rc::Rc};

use ui::{
    AnyElement, AppContext, Bounds, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement, Pixels, Role,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, canvas,
    component::{h_flex, v_flex},
    div, px, relative,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{
    ViewPane,
    pane::{Held, Slot},
    parts::Part,
    style,
};

/// The most panes a split draws.
const MAX_PANES: usize = 3;
/// How far one press of an arrow key moves a divider, in percent; with Shift, ten times.
const STEP: f32 = 2.0;

/// What a split keeps between frames: the sizes the reader made, the divider being dragged,
/// the focus of each divider, and where the split was drawn.
#[derive(Default)]
pub(crate) struct SplitState {
    sizes: Vec<f32>,
    drag: Option<usize>,
    stops: Vec<FocusHandle>,
    at: Rc<Cell<Option<Bounds<Pixels>>>>,
}

/// Sizes in percent for `n` panes: `want` where it gives one finite share per pane, else
/// each pane's own `size`, the panes without one sharing what is left. Always sums to 100.
pub(crate) fn shares(want: Option<&[f32]>, own: &[Option<f32>]) -> Vec<f32> {
    let n = own.len();
    if n == 0 {
        return vec![];
    }
    let given: Vec<f32> = match want.filter(|w| w.len() == n && w.iter().all(|s| s.is_finite())) {
        Some(w) => w.iter().map(|s| s.max(0.0)).collect(),
        None => {
            let set: f32 = own.iter().flatten().map(|s| s.max(0.0)).sum();
            let free = own.iter().filter(|s| s.is_none()).count() as f32;
            let rest = if free > 0.0 {
                (100.0 - set).max(0.0) / free
            } else {
                0.0
            };
            own.iter().map(|s| s.map_or(rest, |s| s.max(0.0))).collect()
        }
    };
    let sum: f32 = given.iter().sum();
    if sum <= 0.0 {
        return vec![100.0 / n as f32; n];
    }
    given.iter().map(|s| s * 100.0 / sum).collect()
}

/// `sizes` with the divider after pane `i` moved to `at` percent, each of the two panes it
/// stands between kept at least its `min` percent; the other panes keep their size.
pub(crate) fn moved(sizes: &[f32], mins: &[f32], i: usize, at: f32) -> Vec<f32> {
    let mut out = sizes.to_vec();
    if i + 1 >= sizes.len() {
        return out;
    }
    let before: f32 = sizes[..i].iter().sum();
    let pair = sizes[i] + sizes[i + 1];
    let lo = mins[i].min(pair / 2.0);
    let hi = pair - mins[i + 1].min(pair / 2.0);
    let first = (at - before).clamp(lo, hi.max(lo));
    out[i] = first;
    out[i + 1] = pair - first;
    out
}

impl ViewPane {
    pub(crate) fn split_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let doc = self.rt.doc();
        let panes: Vec<NodeId> = doc
            .node(id)
            .map(|n| n.children.clone())
            .unwrap_or_default()
            .into_iter()
            .filter(|k| doc.node(*k).is_some_and(|k| k.is("SplitPane")))
            .take(MAX_PANES)
            .collect();
        // A collapsed pane gives its room to the others; one pane always stays.
        let mut shown: Vec<NodeId> = panes
            .iter()
            .copied()
            .filter(|p| !self.flag(*p, "collapsed", frame))
            .collect();
        if shown.is_empty() {
            shown.extend(panes.first());
        }
        let column = self.s(id, "direction", frame).as_deref() == Some("column");
        let state = self.split_state(id, frame, cx);
        let bound: Option<Vec<f32>> = self.rt.has(id, "bind").then(|| {
            let v = self.rt.eval(id, "bind", frame);
            let l = v.as_list().unwrap_or(&[]);
            l.iter()
                .map(|s| s.as_num().unwrap_or(f64::NAN) as f32)
                .collect()
        });
        let own: Vec<Option<f32>> = shown
            .iter()
            .map(|p| self.num(*p, "size", frame).map(|s| s as f32))
            .collect();
        let kept = state.read(cx).sizes.clone();
        let sizes = shares(bound.as_deref().or(Some(&kept[..])), &own);
        state.update(cx, |s, cx| {
            s.sizes = sizes.clone();
            while s.stops.len() + 1 < shown.len() {
                s.stops.push(cx.focus_handle());
            }
        });
        self.note(
            id,
            frame,
            &sizes
                .iter()
                .map(|s| format!("{s:.0}"))
                .collect::<Vec<_>>()
                .join(" "),
        );
        let t = style::tokens(cx);
        let mut row = if column { v_flex() } else { h_flex() }
            .id(self.eid(id, frame))
            .test_support()
            .role(Role::Group)
            .w_full()
            .h(px(views_catalog::size_px(
                &self.s(id, "height", frame).unwrap_or_else(|| "md".into()),
            )))
            .items_stretch()
            .border_1()
            .border_color(t.border)
            .rounded(t.radius)
            .overflow_hidden();
        let at = state.read(cx).at.clone();
        row = row.child(
            canvas(move |b, _, _| at.set(Some(b)), |_, _, _, _| {})
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
        );
        for (ix, &p) in shown.iter().enumerate() {
            self.seen.insert(self.key(p, frame));
            let kids = self.kids(p, frame, window, cx);
            let mut pane = div()
                .id(self.eid(p, frame))
                .test_support()
                .role(Role::Region)
                .flex_basis(relative(sizes[ix] / 100.0))
                .flex_grow(1.)
                .flex_shrink(1.)
                .min_w_0()
                .min_h_0()
                .overflow_scroll()
                .child(v_flex().p_3().gap_2().children(kids));
            if let Some(l) = self.name(p, frame) {
                pane = pane.aria_label(l);
            }
            row = row.child(pane);
            if ix + 1 < shown.len() {
                let before: f32 = sizes[..=ix].iter().sum();
                row = row.child(self.divider(id, frame, ix, before, column, &state, cx));
            }
        }
        let (s1, s2) = (state.clone(), state.clone());
        let f = frame.clone();
        row.on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, cx| {
            let (drag, b) = {
                let s = s1.read(cx);
                (s.drag, s.at.get())
            };
            let (Some(i), Some(b)) = (drag, b) else {
                return;
            };
            if !ev.dragging() {
                s1.update(cx, |s, _| s.drag = None);
                return;
            }
            let (pos, start, len) = if column {
                (ev.position.y, b.origin.y, b.size.height)
            } else {
                (ev.position.x, b.origin.x, b.size.width)
            };
            let at = f32::from(pos - start) * 100.0 / f32::from(len).max(1.0);
            this.split_move(id, &f, &s1, i, at, column, cx);
        }))
        .on_mouse_up(MouseButton::Left, move |_, _, cx| {
            s2.update(cx, |s, _| s.drag = None);
        })
        .into_any_element()
    }

    /// The divider after pane `ix`, standing at `at` percent.
    #[allow(clippy::too_many_arguments)]
    fn divider(
        &self,
        id: NodeId,
        frame: &Frame,
        ix: usize,
        at: f32,
        column: bool,
        state: &Entity<SplitState>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = style::tokens(cx);
        let focus = state.read(cx).stops[ix].clone();
        let (down, keys) = (state.clone(), state.clone());
        let f = frame.clone();
        let bar = div()
            .id(self.eid_as(&format!("sd{ix}-"), id, frame))
            .test_support()
            .role(Role::Splitter)
            .aria_numeric_value(at.round() as f64)
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(100.0)
            .aria_orientation(if column {
                ui::Orientation::Horizontal
            } else {
                ui::Orientation::Vertical
            })
            .track_focus(&focus)
            .flex_none()
            .bg(t.border)
            .hover(|s| s.bg(t.muted_foreground))
            .active(|s| s.bg(t.primary))
            .focus_visible(|s| s.bg(t.ring));
        let bar = if column {
            bar.h(style::step(1)).w_full().cursor_row_resize()
        } else {
            bar.w(style::step(1)).h_full().cursor_col_resize()
        };
        bar.on_mouse_down(MouseButton::Left, move |_: &MouseDownEvent, _, cx| {
            down.update(cx, |s, _| s.drag = Some(ix));
        })
        .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, _, cx| {
            let sizes = keys.read(cx).sizes.clone();
            let here: f32 = sizes[..=ix].iter().sum();
            let step = if ev.keystroke.modifiers.shift {
                STEP * 10.0
            } else {
                STEP
            };
            let to = match (ev.keystroke.key.as_str(), column) {
                ("left", false) | ("up", true) => here - step,
                ("right", false) | ("down", true) => here + step,
                ("home", _) => 0.0,
                ("end", _) => 100.0,
                _ => return,
            };
            cx.stop_propagation();
            this.split_move(id, &f, &keys, ix, to, column, cx);
        }))
        .into_any_element()
    }

    /// Move the divider after pane `i` of a split to `at` percent, and write the sizes.
    #[allow(clippy::too_many_arguments)]
    fn split_move(
        &mut self,
        id: NodeId,
        frame: &Frame,
        state: &Entity<SplitState>,
        i: usize,
        at: f32,
        column: bool,
        cx: &mut Context<Self>,
    ) {
        let extent = self.split_extent(id, column, frame, state, cx);
        let doc = self.rt.doc();
        let shown: Vec<NodeId> = doc
            .node(id)
            .map(|n| n.children.clone())
            .unwrap_or_default()
            .into_iter()
            .filter(|k| doc.node(*k).is_some_and(|k| k.is("SplitPane")))
            .take(MAX_PANES)
            .filter(|p| !self.flag(*p, "collapsed", frame))
            .collect();
        let mins: Vec<f32> = shown
            .iter()
            .map(|p| {
                let word = self.s(*p, "min", frame).unwrap_or_else(|| "xs".into());
                views_catalog::size_px(&word) * 100.0 / extent.max(1.0)
            })
            .collect();
        let sizes = state.read(cx).sizes.clone();
        if mins.len() != sizes.len() {
            return;
        }
        let next = moved(&sizes, &mins, i, at);
        if next == sizes {
            return;
        }
        state.update(cx, |s, _| s.sizes = next.clone());
        let v = Value::list(
            next.iter()
                .map(|s| Value::Num((*s as f64 * 10.0).round() / 10.0))
                .collect(),
        );
        if self.rt.has(id, "bind") {
            let _ = self.rt.write_bind(id, frame, v.clone());
        }
        self.fire(id, "onChange", frame, v, cx);
        cx.notify();
    }

    /// The split's length along its direction, as last drawn, or the pane's width before it.
    fn split_extent(
        &self,
        id: NodeId,
        column: bool,
        frame: &Frame,
        state: &Entity<SplitState>,
        cx: &Context<Self>,
    ) -> f32 {
        match state.read(cx).at.get() {
            Some(b) if column => f32::from(b.size.height),
            Some(b) => f32::from(b.size.width),
            None if column => {
                views_catalog::size_px(&self.s(id, "height", frame).unwrap_or_else(|| "md".into()))
            }
            None => self.width,
        }
    }

    fn split_state(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> Entity<SplitState> {
        let key = self.key(id, frame);
        if let Some(Held {
            slot: Slot::Part(Part::Split(s)),
            ..
        }) = self.held.get(&key)
        {
            return s.clone();
        }
        let s = cx.new(|_| SplitState::default());
        self.held.insert(
            key,
            Held {
                slot: Slot::Part(Part::Split(s.clone())),
                _subs: vec![],
            },
        );
        s
    }
}
