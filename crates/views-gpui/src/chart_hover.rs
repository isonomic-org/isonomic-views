// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a reader does with a chart drawn on the canvas: the pointer over it draws a
//! crosshair, a dot on each series and a box with the values there; a press on a legend
//! entry hides or shows its series. Both are the renderer's state, per chart instance.

use std::{cell::Cell, collections::BTreeSet, rc::Rc};

use ui::{
    AnyElement, Bounds, Context, Hsla, InteractiveElement, IntoElement, MouseMoveEvent,
    ParentElement, Pixels, Point, Role, StatefulInteractiveElement, Styled, TestSupportExt,
    Toggled, canvas,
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
}

/// Where the last paint put a canvas chart: its top-left corner and its plot area.
pub(crate) type Painted = Rc<Cell<Option<(Point<Pixels>, Bounds<Pixels>)>>>;

/// How much a hidden legend entry keeps of its look.
const HIDDEN_ENTRY: f32 = 0.6;

impl ViewPane {
    /// The canvas of `plot`, with the values under the pointer over it.
    pub(crate) fn hovered_plot(
        &mut self,
        id: NodeId,
        frame: &Frame,
        plot: Plot,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        let state = self.charts.entry(key.clone()).or_default().clone();
        let tip = match (state.pointer, state.area.get()) {
            (Some(at), Some((corner, area))) => {
                let local = point(at.x - area.origin.x, at.y - area.origin.y);
                plot.hit(local, area.size).map(|hit| {
                    let (title, rows) = plot.tip(&hit);
                    let h = area.size.height.as_f32();
                    let dots = hit.dots.iter().map(|(s, y)| {
                        Dot::new(point(px(hit.x), px(*y)))
                            .size(style::step(2))
                            .halo(style::step(4))
                            .fill(plot.color(*s))
                    });
                    let mut t = Tooltip::new(local, area.size)
                        .glide(false)
                        .gap(style::step(3))
                        .title(title)
                        .cross_line(CrossLine::new(point(px(hit.x), px(0.))).height(h))
                        .dots(dots);
                    for (color, name, value) in rows {
                        t = t.row(color, name, value);
                    }
                    // Over the plot area, inside the axis labels.
                    div()
                        .id(self.eid_as("tip", id, frame))
                        .test_support()
                        .absolute()
                        .left(area.origin.x - corner.x)
                        .top(area.origin.y - corner.y)
                        .w(area.size.width)
                        .h(area.size.height)
                        .child(t)
                        .into_any_element()
                })
            }
            _ => None,
        };
        let painted = state.area.clone();
        let (k1, k2) = (key.clone(), key);
        div()
            .id(self.eid_as("plot", id, frame))
            .test_support()
            .relative()
            .size_full()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        let area = plot.paint(bounds, window, cx);
                        painted.set(Some((bounds.origin, area)));
                    },
                )
                .size_full(),
            )
            .children(tip)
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
