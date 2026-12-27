// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Paints a drawing's shapes: the view box is fitted into the canvas, keeping its shape and
//! centred, and each shape is filled, then outlined. Outline widths and text sizes are in
//! pixels, so they read the same at any scale.

use ui::{
    App, Bounds, PathBuilder, Pixels, Point, TextAlign, Window,
    component::plot::{PlotLabel, label::Text},
    point, px,
};
use views_runtime::draw::Seg;

use crate::{
    drawing::{Form, Mark},
    style,
};

/// How far a circle's control points sit from its ends, as a share of the radius.
const ARC: f64 = 0.552_284_75;
/// A caption's baseline sits this share of its text size below the top of its line.
const BASELINE: f32 = 0.8;

/// Where a point in the view box falls in `bounds`.
struct Fit {
    origin: Point<Pixels>,
    scale: f64,
    min: (f64, f64),
}

impl Fit {
    fn new(vb: [f64; 4], b: Bounds<Pixels>) -> Fit {
        let (w, h) = (b.size.width.as_f32() as f64, b.size.height.as_f32() as f64);
        let scale = (w / vb[2]).min(h / vb[3]).max(0.0);
        let pad = ((w - vb[2] * scale) / 2.0, (h - vb[3] * scale) / 2.0);
        Fit {
            origin: point(b.origin.x + px(pad.0 as f32), b.origin.y + px(pad.1 as f32)),
            scale,
            min: (vb[0], vb[1]),
        }
    }

    fn at(&self, (x, y): (f64, f64)) -> Point<Pixels> {
        point(
            self.origin.x + px(((x - self.min.0) * self.scale) as f32),
            self.origin.y + px(((y - self.min.1) * self.scale) as f32),
        )
    }
}

pub(crate) fn paint_marks(
    marks: &[Mark],
    vb: [f64; 4],
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let fit = Fit::new(vb, bounds);
    let mut labels = vec![];
    for m in marks {
        if let Form::Text {
            at,
            text,
            anchor,
            size,
        } = &m.form
        {
            let Some(color) = m.fill else { continue };
            let p = fit.at(*at);
            let origin = point(
                p.x - bounds.origin.x,
                p.y - bounds.origin.y - *size * BASELINE,
            );
            let align = match anchor {
                1 => TextAlign::Center,
                2 => TextAlign::Right,
                _ => TextAlign::Left,
            };
            labels.push(
                Text::new(text.clone(), origin, color)
                    .font_size(*size)
                    .align(align),
            );
            continue;
        }
        if let Some(fill) = m.fill {
            let mut b = PathBuilder::fill();
            if outline(&mut b, &m.form, &fit)
                && let Ok(path) = b.build()
            {
                window.paint_path(path, fill);
            }
        }
        if let Some(stroke) = m.stroke
            && m.width > px(0.)
        {
            let mut b = PathBuilder::stroke(m.width);
            if m.dashed {
                b = b.dash_array(&style::mark_dash());
            }
            if outline(&mut b, &m.form, &fit)
                && let Ok(path) = b.build()
            {
                window.paint_path(path, stroke);
            }
        }
    }
    if !labels.is_empty() {
        PlotLabel::new(labels).paint(&bounds, window, cx);
    }
}

/// Adds the outline of `form` to `b`; false when there is nothing to draw.
fn outline(b: &mut PathBuilder, form: &Form, fit: &Fit) -> bool {
    let at = |p| fit.at(p);
    match form {
        Form::Rect { x, y, w, h, r } => {
            if *w <= 0.0 || *h <= 0.0 {
                return false;
            }
            let r = r.min(w / 2.0).min(h / 2.0);
            let (x1, y1) = (x + w, y + h);
            b.move_to(at((x + r, *y)));
            b.line_to(at((x1 - r, *y)));
            b.curve_to(at((x1, y + r)), at((x1, *y)));
            b.line_to(at((x1, y1 - r)));
            b.curve_to(at((x1 - r, y1)), at((x1, y1)));
            b.line_to(at((x + r, y1)));
            b.curve_to(at((*x, y1 - r)), at((*x, y1)));
            b.line_to(at((*x, y + r)));
            b.curve_to(at((x + r, *y)), at((*x, *y)));
            b.close();
        }
        Form::Circle { cx, cy, r } => {
            if *r <= 0.0 {
                return false;
            }
            let k = r * ARC;
            let (c, r) = ((*cx, *cy), *r);
            b.move_to(at((c.0 + r, c.1)));
            for (end, c1, c2) in [
                ((c.0, c.1 + r), (c.0 + r, c.1 + k), (c.0 + k, c.1 + r)),
                ((c.0 - r, c.1), (c.0 - k, c.1 + r), (c.0 - r, c.1 + k)),
                ((c.0, c.1 - r), (c.0 - r, c.1 - k), (c.0 - k, c.1 - r)),
                ((c.0 + r, c.1), (c.0 + k, c.1 - r), (c.0 + r, c.1 - k)),
            ] {
                b.cubic_bezier_to(at(end), at(c1), at(c2));
            }
            b.close();
        }
        Form::Line { a, b: end } => {
            b.move_to(at(*a));
            b.line_to(at(*end));
        }
        Form::Path(segs) => {
            if segs.len() < 2 {
                return false;
            }
            for s in segs {
                match *s {
                    Seg::Move(p) => b.move_to(at(p)),
                    Seg::Line(p) => b.line_to(at(p)),
                    Seg::Quad(c, p) => b.curve_to(at(p), at(c)),
                    Seg::Cubic(c1, c2, p) => b.cubic_bezier_to(at(p), at(c1), at(c2)),
                    Seg::Close => b.close(),
                    _ => {}
                }
            }
        }
        Form::Text { .. } => return false,
    }
    true
}
