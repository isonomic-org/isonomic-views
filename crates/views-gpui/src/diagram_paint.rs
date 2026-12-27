// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The lines of a diagram: arrows between nodes, with a head and an optional label, and a
//! sequence's lifelines.

use ui::{
    App, Bounds, Hsla, PathBuilder, Pixels, TextAlign, Window,
    component::plot::{
        PlotLabel,
        label::{TEXT_HEIGHT, TEXT_SIZE, Text, measure_text_width},
    },
    fill, point, px,
};

use crate::style;

/// How long and how wide an arrow's head is, as shares of a spacing step.
const HEAD: f32 = 2.0;
const HEAD_WIDE: f32 = 1.2;
/// A self message loops out this many spacing steps.
const LOOP: f32 = 6.0;

/// One line to paint, in the diagram's pixels from its top-left corner.
pub(crate) struct Arrow {
    points: Vec<(f32, f32)>,
    head: bool,
    dashed: bool,
    label: Option<(String, (f32, f32))>,
    faint: bool,
}

impl Arrow {
    /// From the edge of one node's box to the edge of another's, along the direction the
    /// diagram runs. An edge back against that direction goes around the outside of both
    /// boxes, so it never crosses a box or the edges going forward.
    pub fn between(
        a: (f32, f32),
        b: (f32, f32),
        (w, h): (f32, f32),
        right: bool,
        label: Option<String>,
        dashed: bool,
    ) -> Arrow {
        // Work as if the diagram ran down; for one that runs right, swap the axes in and out.
        let flip = |(x, y): (f32, f32)| if right { (y, x) } else { (x, y) };
        let (a, b, (w, h)) = (flip(a), flip(b), flip((w, h)));
        let out = LOOP * style::step(1).as_f32();
        let points = if b.1 >= a.1 + h {
            vec![(a.0 + w / 2.0, a.1 + h), (b.0 + w / 2.0, b.1)]
        } else if b.1 + h <= a.1 {
            let side = a.0.max(b.0) + w + out;
            vec![
                (a.0 + w, a.1 + h / 2.0),
                (side, a.1 + h / 2.0),
                (side, b.1 + h / 2.0),
                (b.0 + w, b.1 + h / 2.0),
            ]
        } else if b.0 >= a.0 {
            vec![(a.0 + w, a.1 + h / 2.0), (b.0, b.1 + h / 2.0)]
        } else {
            vec![(a.0, a.1 + h / 2.0), (b.0 + w, b.1 + h / 2.0)]
        };
        let points: Vec<(f32, f32)> = points.into_iter().map(flip).collect();
        // The label sits halfway along the middle segment.
        let (p, q) = (points[(points.len() - 1) / 2], points[points.len() / 2]);
        let mid = ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
        Arrow {
            points,
            head: true,
            dashed,
            label: label.map(|l| (l, mid)),
            faint: false,
        }
    }

    /// The furthest right and down this arrow's line reaches.
    pub fn reach(&self) -> (f32, f32) {
        self.points
            .iter()
            .fold((0.0f32, 0.0f32), |(x, y), p| (x.max(p.0), y.max(p.1)))
    }

    /// A sequence's message at height `y`.
    pub fn message(a: f32, b: f32, y: f32, label: Option<String>, dashed: bool) -> Arrow {
        let step = style::step(1).as_f32();
        let points = if (a - b).abs() < 1.0 {
            let out = a + LOOP * step;
            vec![(a, y), (out, y), (out, y + 2.0 * step), (a, y + 2.0 * step)]
        } else {
            vec![(a, y), (b, y)]
        };
        let mid = (
            (a + b) / 2.0
                + if (a - b).abs() < 1.0 {
                    LOOP * step
                } else {
                    0.0
                },
            y - step,
        );
        Arrow {
            points,
            head: true,
            dashed,
            label: label.map(|l| (l, mid)),
            faint: false,
        }
    }

    /// A sequence node's dashed line down.
    pub fn lifeline(x: f32, top: f32, bottom: f32) -> Arrow {
        Arrow {
            points: vec![(x, top), (x, bottom)],
            head: false,
            dashed: true,
            label: None,
            faint: true,
        }
    }
}

/// Paints `arrows` with `muted` for lifelines, `ink` for arrows and labels on `paper`.
pub(crate) fn paint_arrows(
    arrows: &[Arrow],
    (muted, ink, paper): (Hsla, Hsla, Hsla),
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let at = |(x, y): (f32, f32)| point(bounds.origin.x + px(x), bounds.origin.y + px(y));
    let step = style::step(1).as_f32();
    let mut labels = vec![];
    for a in arrows {
        let color = if a.faint { muted } else { ink.opacity(0.7) };
        let mut b = PathBuilder::stroke(style::hairline());
        if a.dashed {
            b = b.dash_array(&style::mark_dash());
        }
        let Some(first) = a.points.first() else {
            continue;
        };
        b.move_to(at(*first));
        for p in &a.points[1..] {
            b.line_to(at(*p));
        }
        if let Ok(path) = b.build() {
            window.paint_path(path, color);
        }
        if a.head && a.points.len() >= 2 {
            let (p, q) = (a.points[a.points.len() - 2], a.points[a.points.len() - 1]);
            let (dx, dy) = (q.0 - p.0, q.1 - p.1);
            let len = (dx * dx + dy * dy).sqrt().max(1e-3);
            let (ux, uy) = (dx / len, dy / len);
            let (l, s) = (HEAD * step, HEAD_WIDE * step);
            let base = (q.0 - ux * l, q.1 - uy * l);
            let mut head = PathBuilder::fill();
            head.add_polygon(
                &[
                    at(q),
                    at((base.0 - uy * s, base.1 + ux * s)),
                    at((base.0 + uy * s, base.1 - ux * s)),
                ],
                true,
            );
            if let Ok(path) = head.build() {
                window.paint_path(path, color);
            }
        }
        if let Some((text, (x, y))) = &a.label {
            // A patch of paper behind the label, so the line does not run through it.
            let half = measure_text_width(&text.clone().into(), px(TEXT_SIZE), window) / 2.0 + step;
            let top = *y - 2.0 * step;
            window.paint_quad(fill(
                Bounds::from_corners(at((x - half, top)), at((x + half, top + TEXT_HEIGHT))),
                paper,
            ));
            labels.push(
                Text::new(text.clone(), point(px(*x), px(*y - 2.0 * step)), muted)
                    .align(TextAlign::Center),
            );
        }
    }
    if !labels.is_empty() {
        PlotLabel::new(labels).paint(&bounds, window, cx);
    }
}
