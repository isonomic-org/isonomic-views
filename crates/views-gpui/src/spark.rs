// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A sparkline: each series as a thin line from its lowest to its highest value, with no
//! axes, grid, labels or legend, small enough for a `Stat` or a table cell. A gap breaks the
//! line; a lone value between gaps is a dot.

use ui::{
    AnyElement, Bounds, Hsla, IntoElement, Pixels, Styled, Window, canvas,
    component::plot::shape::Line, fill, point, px, size,
};
use views_runtime::{ChartData, extent, share_of};

use crate::{plot_marks::runs, style};

/// The series of `data` as lines in `colors`.
pub(crate) fn sparkline(data: &ChartData, colors: Vec<Hsla>) -> AnyElement {
    let lines: Vec<(Hsla, Vec<Option<f64>>)> = colors
        .into_iter()
        .zip(data.series.iter().map(|s| s.values.clone()))
        .collect();
    let range = extent(lines.iter().flat_map(|l| l.1.iter().flatten().copied()));
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| paint(&lines, range, bounds, window),
    )
    .size_full()
    .into_any_element()
}

/// Where a value sits from the bottom (0) to the top (1); a flat line sits in the middle.
fn height_of(v: f64, (lo, hi): (f64, f64)) -> f32 {
    share_of(v, lo, hi).map_or(0.5, |at| at as f32)
}

fn paint(
    lines: &[(Hsla, Vec<Option<f64>>)],
    range: Option<(f64, f64)>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let Some(range) = range else {
        return;
    };
    // Room for the stroke at the top and bottom.
    let pad = style::sparkline_stroke().as_f32();
    let w = bounds.size.width.as_f32();
    let h = (bounds.size.height.as_f32() - pad * 2.).max(1.);
    for (color, values) in lines {
        let n = values.len();
        let x = |i: usize| {
            if n > 1 {
                w * i as f32 / (n - 1) as f32
            } else {
                w / 2.
            }
        };
        for run in runs(values) {
            let points: Vec<(f32, f32)> = (run.iter())
                .map(|(i, v)| (x(*i), pad + h * (1. - height_of(*v, range))))
                .collect();
            if let [(x, y)] = points.as_slice() {
                let r = pad;
                let b = Bounds::new(
                    bounds.origin + point(px(x - r), px(y - r)),
                    size(px(r * 2.), px(r * 2.)),
                );
                window.paint_quad(fill(b, *color).corner_radii(px(r)));
                continue;
            }
            Line::new()
                .data(points)
                .x(|p| Some(p.0))
                .y(|p| Some(p.1))
                .stroke(*color)
                .stroke_width(style::sparkline_stroke())
                .paint(&bounds, window);
        }
    }
}
