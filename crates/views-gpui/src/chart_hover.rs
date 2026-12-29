// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a reader does with a chart drawn on the canvas: the pointer over it draws a
//! crosshair, a dot on each series and a box with the values there; a press on a legend
//! entry hides or shows its series. Both are the renderer's state, per chart instance.

use std::{cell::Cell, collections::BTreeSet, rc::Rc};

use ui::{
    AnyElement, Bounds, Context, FocusHandle, Hsla, InteractiveElement, IntoElement, KeyDownEvent,
    MouseMoveEvent, ParentElement, Pixels, Point, Role, StatefulInteractiveElement, Styled,
    TestSupportExt, Toggled, Window,
    component::{
        h_flex,
        plot::tooltip::{CrossLine, Dot, Tooltip},
    },
    div, point, px,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, plot::Plot, style};

/// A chart's state: the legend entries the reader hid (by their place in the legend, so a
/// rename keeps them), where the pointer is, and the plot area the last paint drew.
#[derive(Clone, Default)]
pub(crate) struct ChartState {
    pub(crate) hidden: BTreeSet<usize>,
    pub(crate) pointer: Option<Point<Pixels>>,
    /// The canvas's top-left corner and the plot area, as the last paint drew them.
    pub(crate) area: Painted,
    /// The point the keyboard walked to, and the chart's Tab stop.
    pub(crate) walk: Option<usize>,
    pub(crate) focus: Option<FocusHandle>,
}

/// What a canvas chart is called while the keyboard is on it but on no point yet.
const WALK_HINT: &str = "Chart. Press an arrow key to read its points.";

/// Where a key pressed on a chart of `n` points moves its point from `at`: `Some(None)` lets
/// go of it, `None` is a key the chart does not take.
fn walk_to(at: Option<usize>, n: usize, ev: &KeyDownEvent) -> Option<Option<usize>> {
    let m = ev.keystroke.modifiers;
    if m.control || m.alt || m.platform || m.shift || n == 0 {
        return None;
    }
    let last = n - 1;
    Some(Some(match ev.keystroke.key.as_str() {
        "left" | "up" => at.map_or(0, |i| i.saturating_sub(1)),
        "right" | "down" => at.map_or(0, |i| (i + 1).min(last)),
        "home" => 0,
        "end" => last,
        "escape" if at.is_some() => return Some(None),
        _ => return None,
    }))
}

/// Where the last paint put a canvas chart: its top-left corner and its plot area.
pub(crate) type Painted = Rc<Cell<Option<(Point<Pixels>, Bounds<Pixels>)>>>;

/// How much a hidden legend entry keeps of its look.
const HIDDEN_ENTRY: f32 = 0.6;

impl ViewPane {
    /// The canvas of `plot`, with the values under the pointer over it, or at the point the
    /// keyboard walked to. The plot is one Tab stop: Left and Right (Up and Down) step from
    /// point to point, Home and End go to the first and the last, Escape lets go. The point
    /// is read out as the plot's name, `points` giving each one's words.
    pub(crate) fn hovered_plot(
        &mut self,
        id: NodeId,
        frame: &Frame,
        mut plot: Plot,
        points: Vec<String>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let key = self.key(id, frame);
        let state = self.charts.entry(key.clone()).or_default();
        let focus = (state.focus)
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone();
        let state = state.clone();
        let focused = focus.is_focused(window);
        let n = plot.len();
        let walk = state.walk.filter(|i| focused && *i < n);
        let tip = state.area.get().and_then(|(corner, area)| {
            let (hit, at) = match (state.pointer, walk) {
                (Some(at), _) => {
                    let local = point(at.x - area.origin.x, at.y - area.origin.y);
                    (plot.hit(local, area.size)?, local)
                }
                (None, Some(i)) => {
                    let hit = plot.at(i, area.size)?;
                    let &(_, x, y) = hit.dots.first()?;
                    (hit, point(px(x), px(y)))
                }
                _ => return None,
            };
            let (title, rows) = plot.tip(&hit);
            let h = area.size.height.as_f32();
            let dots = hit.dots.iter().map(|(s, x, y)| {
                Dot::new(point(px(*x), px(*y)))
                    .size(style::step(2))
                    .halo(style::step(4))
                    .fill(plot.color(*s))
            });
            let mut t = Tooltip::new(at, area.size)
                .glide(false)
                .gap(style::step(3))
                .title(title)
                .dots(dots);
            if let Some(x) = hit.cross {
                t = t.cross_line(CrossLine::new(point(px(x), px(0.))).height(h));
            }
            for (color, name, value) in rows {
                t = t.row(color, name, value);
            }
            // Over the plot area, inside the axis labels.
            Some(
                div()
                    .id(self.eid_as("tip", id, frame))
                    .test_support()
                    .absolute()
                    .left(area.origin.x - corner.x)
                    .top(area.origin.y - corner.y)
                    .w(area.size.width)
                    .h(area.size.height)
                    .child(t)
                    .into_any_element(),
            )
        });
        let name = match walk.and_then(|i| points.get(i)) {
            Some(p) => p.clone(),
            None => WALK_HINT.to_string(),
        };
        plot.id = Some(self.eid_as("draw", id, frame));
        plot.painted = state.area.clone();
        let ring = (focused && window.last_input_was_keyboard()).then(|| style::row_ring(&theme));
        let (k1, k2, k3) = (key.clone(), key.clone(), key);
        div()
            .id(self.eid_as("plot", id, frame))
            .test_support()
            .relative()
            .size_full()
            .role(Role::Group)
            .aria_label(name)
            .track_focus(&focus)
            .child(plot)
            .children(tip)
            .children(ring)
            .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, _, cx| {
                if let Some(c) = this.charts.get_mut(&k3)
                    && let Some(to) = walk_to(c.walk, n, ev)
                {
                    c.walk = to;
                    c.pointer = None;
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, cx| {
                if let Some(c) = this.charts.get_mut(&k1) {
                    c.pointer = Some(ev.position);
                    cx.notify();
                }
            }))
            .on_hover(cx.listener(move |this, inside: &bool, _, cx| {
                if !*inside && let Some(c) = this.charts.get_mut(&k2) {
                    c.pointer = None;
                    cx.notify();
                }
            }))
            .into_any_element()
    }

    /// The legend: an entry per series (a pie's per slice), each a toggle that hides or
    /// shows it. A hidden entry dims and its swatch becomes an outline.
    pub(crate) fn legend(
        &mut self,
        id: NodeId,
        frame: &Frame,
        keys: Vec<(Hsla, String)>,
        hidden: &BTreeSet<usize>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let key = self.key(id, frame);
        h_flex()
            .id(self.eid_as("legend", id, frame))
            .flex_wrap()
            .gap_x_3()
            .gap_y_1()
            .text_xs()
            .text_color(theme.muted_foreground)
            .role(Role::Group)
            .aria_label("Legend")
            .children(keys.into_iter().enumerate().map(|(i, (color, label))| {
                let off = hidden.contains(&i);
                let swatch = div().size(style::step(2)).rounded(style::round());
                let swatch = if off {
                    swatch.border_1().border_color(color)
                } else {
                    swatch.bg(color)
                };
                let state = if off { "hidden" } else { "shown" };
                let key = key.clone();
                h_flex()
                    .id(self.chart_key_id(id, frame, i))
                    .gap_1()
                    .items_center()
                    .cursor_pointer()
                    .role(Role::Button)
                    .aria_toggled(if off { Toggled::False } else { Toggled::True })
                    .aria_label(format!("{label}, {state}"))
                    .when_off(off)
                    .child(swatch)
                    .child(label)
                    .test_support()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let c = this.charts.entry(key.clone()).or_default();
                        if !c.hidden.remove(&i) {
                            c.hidden.insert(i);
                        }
                        cx.notify();
                    }))
            }))
            .into_any_element()
    }

    /// The element ID of the legend's entry `i`. For tests.
    #[doc(hidden)]
    pub fn chart_key_id(&self, id: NodeId, frame: &Frame, i: usize) -> ui::ElementId {
        self.eid_as(&format!("lg{i}-"), id, frame)
    }

    /// The element IDs of a chart's figure, which names and sums it up, and of the table of
    /// its records for assistive technology. For tests.
    #[doc(hidden)]
    pub fn chart_figure_ids(&self, id: NodeId, frame: &Frame) -> (ui::ElementId, ui::ElementId) {
        (
            self.eid_as("chart", id, frame),
            self.eid_as("data", id, frame),
        )
    }

    /// The element ID of a canvas chart, which shows the values under the pointer, and of
    /// the box of values it shows there. For tests.
    #[doc(hidden)]
    pub fn chart_plot_ids(&self, id: NodeId, frame: &Frame) -> (ui::ElementId, ui::ElementId) {
        (
            self.eid_as("plot", id, frame),
            self.eid_as("tip", id, frame),
        )
    }
}

/// A legend entry the reader hid keeps part of its look.
trait Dim {
    fn when_off(self, off: bool) -> Self;
}

impl<E: Styled> Dim for E {
    fn when_off(self, off: bool) -> Self {
        if off {
            self.opacity(HIDDEN_ENTRY)
        } else {
            self
        }
    }
}
