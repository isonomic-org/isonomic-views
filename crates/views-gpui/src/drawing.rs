// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Drawing`: shapes, paths and text in the drawing's own units, scaled to fit. The shapes
//! are worked out from the node map (through `If`, `For` and `Group`) and painted on one
//! canvas; a shape with `onClick` or a `label` also gets a box over it that takes the
//! pointer, the focus and Enter, and shows its label under the pointer.

use ui::{
    AnyElement, Context, Hsla, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Role,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, canvas,
    component::tooltip::Tooltip, div, px, relative,
};
use views_ir::{Kind, NodeId};
use views_runtime::{
    Chain, Frame,
    draw::{Seg, parse_path, view_box},
};

use crate::{ViewPane, drawing_paint::paint_marks, style};

/// More shapes than this in one drawing are left out, with a warning.
pub(crate) const MAX_MARKS: usize = 10_000;
/// How much of the accent a shape's hover box and pressed box take.
const HOVER_FILL: f32 = 0.12;
const PRESS_FILL: f32 = 0.24;

/// What a shape is.
#[derive(Clone, Debug)]
pub(crate) enum Form {
    Rect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        r: f64,
    },
    Circle {
        cx: f64,
        cy: f64,
        r: f64,
    },
    Line {
        a: (f64, f64),
        b: (f64, f64),
    },
    Path(Vec<Seg>),
    Text {
        at: (f64, f64),
        text: String,
        anchor: u8,
        size: ui::Pixels,
    },
}

/// One shape ready to paint, in the drawing's units.
#[derive(Clone, Debug)]
pub(crate) struct Mark {
    pub form: Form,
    pub fill: Option<Hsla>,
    pub stroke: Option<Hsla>,
    pub width: ui::Pixels,
    pub dashed: bool,
    /// The node and instance it came from, when it takes a press or shows a label.
    pub hit: Option<(NodeId, Frame, Option<String>, bool)>,
}

impl Mark {
    /// The box it covers: min x, min y, max x, max y.
    fn bounds(&self) -> (f64, f64, f64, f64) {
        match &self.form {
            Form::Rect { x, y, w, h, .. } => (*x, *y, x + w, y + h),
            Form::Circle { cx, cy, r } => (cx - r, cy - r, cx + r, cy + r),
            Form::Line { a, b } => (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)),
            Form::Path(segs) => views_runtime::draw::PathData {
                segs: segs.clone(),
                problem: None,
            }
            .bounds()
            .unwrap_or_default(),
            Form::Text { at, .. } => (at.0, at.1, at.0, at.1),
        }
    }
}

impl ViewPane {
    pub(crate) fn drawing_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = style::tokens(cx);
        let written = self.s(id, "viewBox", frame).unwrap_or_default();
        let vb = view_box(&written);
        let problem = vb.is_none().then(|| {
            (
                format!("'{written}' is not a view box; nothing is drawn"),
                "write four numbers, min-x min-y width height, with a width and height above 0"
                    .to_string(),
            )
        });
        self.rt.checked_found(id, "viewBox", frame, problem);
        let label = self.s(id, "label", frame).unwrap_or_default();
        let name = match self.s(id, "description", frame) {
            Some(d) => format!("{label}. {d}"),
            None => label,
        };
        self.note(id, frame, &name);
        let height = self
            .s(id, "height", frame)
            .map(|w| views_catalog::size_px(&w));
        let Some(vb) = vb else {
            return div()
                .w_full()
                .h(px(height.unwrap_or(views_catalog::size_px("sm"))))
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(t.muted_foreground)
                .child("Nothing to draw")
                .into_any_element();
        };
        let kids = self
            .rt
            .doc()
            .node(id)
            .map(|n| n.children.clone())
            .unwrap_or_default();
        let mut marks = vec![];
        self.marks(&kids, frame, (0.0, 0.0), &mut marks, &t);
        let cut = marks.len() > MAX_MARKS;
        marks.truncate(MAX_MARKS);
        let warn = cut.then(|| {
            (
                format!("the drawing has more than {MAX_MARKS} shapes; the rest is left out"),
                "draw fewer shapes, or sum them up".to_string(),
            )
        });
        self.rt.checked_found(id, "children", frame, warn);

        let ratio = (vb[2] / vb[3]) as f32;
        let boxes: Vec<AnyElement> = (marks.iter().enumerate())
            .filter_map(|(i, m)| Some((i, m, m.hit.clone()?)))
            .map(|(i, m, hit)| self.mark_box(i, m, hit, vb, &t, cx))
            .collect();
        let painted = marks;
        let plane = div()
            .relative()
            .size_full()
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| paint_marks(&painted, vb, bounds, window, cx),
                )
                .size_full(),
            )
            .children(boxes);
        // The drawing keeps its view box's shape: across the width, or inside the height.
        let inner = match height {
            Some(_) => div().h_full().max_w_full().mx_auto().aspect_ratio(ratio),
            None => div().w_full().aspect_ratio(ratio),
        };
        let outer = div()
            .id(self.eid(id, frame))
            .test_support()
            .role(Role::Image)
            .aria_label(name)
            .w_full()
            .overflow_hidden();
        let outer = match height {
            Some(h) => outer.h(px(h)),
            None => outer,
        };
        outer.child(inner.child(plane)).into_any_element()
    }

    /// The box over an interactive shape, placed by its share of the view box.
    fn mark_box(
        &mut self,
        i: usize,
        m: &Mark,
        (node, frame, tip, click): (NodeId, Frame, Option<String>, bool),
        vb: [f64; 4],
        t: &style::Tokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (x0, y0, x1, y1) = m.bounds();
        let share = |v: f64, lo: f64, span: f64| (((v - lo) / span) as f32).clamp(0., 1.);
        let mut b = div()
            .id(self.eid_as(&format!("mk{i}-"), node, &frame))
            .test_support()
            .absolute()
            .left(relative(share(x0, vb[0], vb[2])))
            .top(relative(share(y0, vb[1], vb[3])))
            .w(relative(share(x1, vb[0], vb[2]) - share(x0, vb[0], vb[2])))
            .h(relative(share(y1, vb[1], vb[3]) - share(y0, vb[1], vb[3])))
            .rounded(t.radius * 0.5);
        if let Some(text) = tip.clone() {
            b = b
                .aria_label(text.clone())
                .tooltip(move |window, cx| Tooltip::new(text.clone()).build(window, cx));
        }
        if !click {
            return b.role(Role::Image).into_any_element();
        }
        let focus = self.stop_focus(self.key(node, &frame), cx).tab_stop(true);
        let (fk, fc) = (frame.clone(), frame.clone());
        b.role(Role::Button)
            .cursor_pointer()
            .track_focus(&focus)
            .hover(|s| s.bg(t.primary.opacity(HOVER_FILL)))
            .active(|s| s.bg(t.primary.opacity(PRESS_FILL)))
            .focus(|s| s.border_2().border_color(t.ring))
            .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, _, cx| {
                let m = ev.keystroke.modifiers;
                let plain = !(m.control || m.alt || m.platform || m.shift);
                if plain && matches!(ev.keystroke.key.as_str(), "enter" | "space") {
                    cx.stop_propagation();
                    this.fire(node, "onClick", &fk, views_runtime::Value::Null, cx);
                }
            }))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.fire(node, "onClick", &fc, views_runtime::Value::Null, cx);
            }))
            .into_any_element()
    }

    /// The shapes of `ids`, through `If`, `For` and `Group`, moved by `off`.
    fn marks(
        &mut self,
        ids: &[NodeId],
        frame: &Frame,
        off: (f64, f64),
        out: &mut Vec<Mark>,
        t: &style::Tokens,
    ) {
        let mut chain = Chain::default();
        for &id in ids {
            if out.len() > MAX_MARKS {
                return;
            }
            let Some(n) = self.rt.doc().node(id) else {
                continue;
            };
            if n.kind != Kind::Element {
                continue;
            }
            let (tag, kids) = (n.tag.clone(), n.children.clone());
            if let Some(shown) = self.rt.branch(id, frame, &mut chain) {
                if shown {
                    self.marks(&kids, frame, off, out, t);
                }
                continue;
            }
            match tag.as_str() {
                "For" => {
                    let (frames, _) = self.rt.for_items(id, frame);
                    for f in frames {
                        self.marks(&kids, &f, off, out, t);
                    }
                }
                "Group" => {
                    let d = (
                        self.at(id, "x", frame) + off.0,
                        self.at(id, "y", frame) + off.1,
                    );
                    self.marks(&kids, frame, d, out, t);
                }
                _ => {
                    if let Some(m) = self.mark(id, &tag, frame, off, t) {
                        out.push(m);
                    }
                }
            }
        }
    }

    fn at(&self, id: NodeId, prop: &str, frame: &Frame) -> f64 {
        self.num(id, prop, frame)
            .filter(|v| v.is_finite())
            .unwrap_or(0.0)
    }

    fn color(
        &self,
        id: NodeId,
        prop: &str,
        frame: &Frame,
        t: &style::Tokens,
    ) -> Option<Option<Hsla>> {
        let w = self.rt.checked_text(id, prop, frame, |w| {
            (!views_catalog::is_mark_color(w)).then(|| {
                (
                    format!("'{w}' is not a palette color or a tone"),
                    "use a palette color such as chart-1, a tone such as accent, or none"
                        .to_string(),
                )
            })
        })?;
        Some(
            views_catalog::is_mark_color(&w)
                .then(|| style::mark_color(t, &w))
                .flatten(),
        )
    }

    fn mark(
        &mut self,
        id: NodeId,
        tag: &str,
        frame: &Frame,
        off: (f64, f64),
        t: &style::Tokens,
    ) -> Option<Mark> {
        let at = |this: &Self, p: &str| this.at(id, p, frame);
        let (dx, dy) = off;
        let form = match tag {
            "Rect" => Form::Rect {
                x: at(self, "x") + dx,
                y: at(self, "y") + dy,
                w: at(self, "width").max(0.0),
                h: at(self, "height").max(0.0),
                r: at(self, "radius").max(0.0),
            },
            "Circle" => Form::Circle {
                cx: at(self, "cx") + dx,
                cy: at(self, "cy") + dy,
                r: at(self, "r").max(0.0),
            },
            "Line" => Form::Line {
                a: (at(self, "x1") + dx, at(self, "y1") + dy),
                b: (at(self, "x2") + dx, at(self, "y2") + dy),
            },
            "Path" => {
                let d = self.s(id, "d", frame).unwrap_or_default();
                let parsed = parse_path(&d);
                let problem = parsed.problem.clone().map(|p| {
                    (
                        format!("path data: {p}"),
                        "only the part before it is drawn".to_string(),
                    )
                });
                self.rt.checked_found(id, "d", frame, problem);
                let segs = parsed.segs.into_iter().map(|s| shift(s, off)).collect();
                Form::Path(segs)
            }
            "Caption" => {
                let text = self
                    .s(id, "text", frame)
                    .unwrap_or_else(|| self.rt.text(id, frame));
                let anchor = match self.s(id, "anchor", frame).as_deref() {
                    Some("middle") => 1,
                    Some("end") => 2,
                    _ => 0,
                };
                let size = style::caption_size(&self.s(id, "size", frame).unwrap_or_default());
                let color = self
                    .color(id, "color", frame, t)
                    .flatten()
                    .or(Some(t.foreground));
                return Some(Mark {
                    form: Form::Text {
                        at: (at(self, "x") + dx, at(self, "y") + dy),
                        text,
                        anchor,
                        size,
                    },
                    fill: color,
                    stroke: None,
                    width: px(0.),
                    dashed: false,
                    hit: None,
                });
            }
            _ => return None,
        };
        let line = matches!(form, Form::Line { .. });
        let fill = if line {
            None
        } else {
            self.color(id, "fill", frame, t).unwrap_or(Some(t.chart[0]))
        };
        let stroke = match self.color(id, "stroke", frame, t) {
            Some(c) => c,
            None if line => Some(t.muted_foreground),
            None => None,
        };
        let width = self
            .num(id, "strokeWidth", frame)
            .filter(|w| w.is_finite() && *w >= 0.0)
            .map(|w| px(w as f32))
            .unwrap_or(style::mark_stroke());
        let click = self.rt.has(id, "onClick");
        let tip = self.s(id, "label", frame);
        let hit = (click || tip.is_some()).then(|| (id, frame.clone(), tip, click));
        Some(Mark {
            form,
            fill,
            stroke,
            width,
            dashed: self.flag(id, "dashed", frame),
            hit,
        })
    }
}

fn shift(s: Seg, (dx, dy): (f64, f64)) -> Seg {
    let m = |p: (f64, f64)| (p.0 + dx, p.1 + dy);
    match s {
        Seg::Move(p) => Seg::Move(m(p)),
        Seg::Line(p) => Seg::Line(m(p)),
        Seg::Quad(c, p) => Seg::Quad(m(c), m(p)),
        Seg::Cubic(a, b, p) => Seg::Cubic(m(a), m(b), m(p)),
        other => other,
    }
}
