// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The marks of a canvas chart: bars (up or across) that grow from zero as the chart draws
//! in, and lines, areas and dots revealed from the left. A null value is a gap: no bar, and
//! a break in a line or an area, where a lone value between gaps is a dot.

use ui::{
    Bounds, ContentMask, Hsla, Pixels, Window,
    component::plot::shape::{Area, Line},
    fill, point, px, size,
};

use crate::{
    plot::{AREA_FILL, Mark, Plot, Series, share},
    style,
};

/// The share of a band its bars fill.
const BAND: f32 = 0.8;
/// How much of a scatter dot's color it keeps, so where many lie on one another shows.
const DOT_FILL: f32 = 0.7;

/// The runs of `values` between gaps, as (record, value) pairs.
pub(crate) fn runs(values: &[Option<f64>]) -> Vec<Vec<(usize, f64)>> {
    let mut out: Vec<Vec<(usize, f64)>> = vec![];
    let mut run = vec![];
    for (i, v) in values.iter().enumerate() {
        match v {
            Some(v) => run.push((i, *v)),
            None if !run.is_empty() => out.push(std::mem::take(&mut run)),
            None => {}
        }
    }
    if !run.is_empty() {
        out.push(run);
    }
    out
}

impl Plot {
    /// The width (or, across, the height) of one record's band in a plot area `w` by `h`.
    pub(crate) fn step(&self, w: f32, h: f32) -> f32 {
        let n = self.labels.len().max(1) as f32;
        if self.horizontal { h / n } else { w / n }
    }

    /// Where value `v` sits along the value axis of a plot area `w` by `h`: from the top
    /// down, or, across, from the left.
    pub(crate) fn value_px(&self, v: f64, w: f32, h: f32) -> f32 {
        if self.horizontal {
            w * share(v, &self.y_ticks)
        } else {
            h * (1. - share(v, &self.y_ticks))
        }
    }

    pub(crate) fn marks(&self, area: Bounds<Pixels>, window: &mut Window) {
        let (w, h) = (area.size.width.as_f32(), area.size.height.as_f32());
        match self.mark {
            Mark::Bars => return self.bars(area, w, h, window),
            Mark::Cells => return self.cells(area, w, h, window),
            _ => {}
        }
        // Drawn in from the left: everything past the reveal is masked.
        let reveal = Bounds::new(
            area.origin - point(px(w), px(h)),
            size(px(w * (1. + self.appear)), px(h * 3.)),
        );
        let mask = ContentMask { bounds: reveal };
        window.with_content_mask(Some(mask), |window| match self.mark {
            Mark::Lines => self.lines(area, w, h, window),
            Mark::Areas => self.areas(area, w, h, window),
            _ => self.dots(area, w, h, window),
        });
    }

    fn bars(&self, area: Bounds<Pixels>, w: f32, h: f32, window: &mut Window) {
        let step = self.step(w, h);
        let group = (step * BAND).min(style::size(16).as_f32());
        let k = if self.stacked {
            1
        } else {
            self.series.len().max(1)
        };
        let bar = group / k as f32;
        // A hair between the bars of a group.
        let gap = if k > 1 {
            style::hairline().as_f32()
        } else {
            0.
        };
        let grow = self.appear as f64;
        for (s, d) in self.series.iter().enumerate() {
            let at = if self.stacked { 0. } else { s as f32 * bar };
            for (i, &(a, b)) in d.spans.iter().enumerate() {
                if d.values.get(i).copied().flatten().is_none() {
                    continue;
                }
                let (a, b) = (self.value_px(a * grow, w, h), self.value_px(b * grow, w, h));
                let (lo, hi) = (a.min(b), a.max(b));
                let across = (i as f32 + 0.5) * step - group / 2. + at + gap / 2.;
                let thick = (bar - gap).max(0.);
                let r = if self.horizontal {
                    Bounds::new(
                        area.origin + point(px(lo), px(across)),
                        size(px(hi - lo), px(thick)),
                    )
                } else {
                    Bounds::new(
                        area.origin + point(px(across), px(lo)),
                        size(px(thick), px(hi - lo)),
                    )
                };
                window.paint_quad(fill(r, d.color));
            }
        }
    }

    fn lines(&self, area: Bounds<Pixels>, w: f32, h: f32, window: &mut Window) {
        let step = self.step(w, h);
        for d in &self.series {
            for run in runs(&d.values) {
                let points: Vec<(f32, f32)> = (run.iter())
                    .map(|(i, v)| ((*i as f32 + 0.5) * step, self.value_px(*v, w, h)))
                    .collect();
                if let [(x, y)] = points.as_slice() {
                    self.dot(area, *x, *y, style::ring().as_f32(), d, window);
                    continue;
                }
                Line::new()
                    .data(points)
                    .x(|p| Some(p.0))
                    .y(|p| Some(p.1))
                    .stroke(d.color)
                    .stroke_width(style::ring())
                    .paint(&area, window);
            }
        }
    }

    fn areas(&self, area: Bounds<Pixels>, w: f32, h: f32, window: &mut Window) {
        let step = self.step(w, h);
        let base = self.value_px(0.0, w, h);
        // Stacked, the highest band is painted first and each lower one over it, in a
        // color that hides what it covers.
        let order: Vec<&Series> = if self.stacked {
            self.series.iter().rev().collect()
        } else {
            self.series.iter().collect()
        };
        for d in order {
            let tint = d.color.opacity(AREA_FILL);
            for run in runs(&d.values) {
                let points: Vec<(f32, f32)> = (run.iter())
                    .map(|(i, _)| {
                        let top = d.spans.get(*i).map_or(0.0, |s| s.1);
                        ((*i as f32 + 0.5) * step, self.value_px(top, w, h))
                    })
                    .collect();
                if let [(x, y)] = points.as_slice() {
                    self.dot(area, *x, *y, style::ring().as_f32(), d, window);
                    continue;
                }
                Area::new()
                    .data(points)
                    .x(|p| Some(p.0))
                    .y0(base)
                    .y1(|p| Some(p.1))
                    .fill(if self.stacked {
                        self.background.blend(tint)
                    } else {
                        tint
                    })
                    .stroke(d.color)
                    .paint(&area, window);
            }
        }
    }

    fn dots(&self, area: Bounds<Pixels>, w: f32, h: f32, window: &mut Window) {
        let x = |v: f64| w * share(v, &self.x_ticks);
        for d in &self.series {
            for (i, (xv, yv)) in self.xs.iter().zip(&d.values).enumerate() {
                let (Some(xv), Some(yv)) = (xv, yv) else {
                    continue;
                };
                let r = self.radius(i);
                let c = d.color.opacity(DOT_FILL);
                let at = area.origin + point(px(x(*xv) - r), px(self.value_px(*yv, w, h) - r));
                let b = Bounds::new(at, size(px(r * 2.), px(r * 2.)));
                window.paint_quad(fill(b, c).corner_radii(px(r)));
            }
        }
    }

    /// The color of a heat map's cell of value `v`: a step of the sequential palette.
    pub(crate) fn heat(&self, v: f64) -> Hsla {
        let base = self.series.first().map_or(self.text, |s| s.color);
        style::sequential(self.background, base, share(v, &self.y_ticks))
    }

    /// The size of a heat map's cell in a plot area `w` by `h`.
    pub(crate) fn cell(&self, w: f32, h: f32) -> (f32, f32) {
        (
            w / self.series.len().max(1) as f32,
            h / self.labels.len().max(1) as f32,
        )
    }

    /// A heat map's cells, fading in as it draws in; a gap is no cell.
    fn cells(&self, area: Bounds<Pixels>, w: f32, h: f32, window: &mut Window) {
        let (cw, ch) = self.cell(w, h);
        let gap = style::hairline().as_f32();
        for (j, d) in self.series.iter().enumerate() {
            for (i, v) in d.values.iter().enumerate() {
                let Some(v) = v else { continue };
                let b = Bounds::new(
                    area.origin + point(px(j as f32 * cw + gap / 2.), px(i as f32 * ch + gap / 2.)),
                    size(px((cw - gap).max(0.)), px((ch - gap).max(0.))),
                );
                window.paint_quad(fill(b, self.heat(*v).opacity(self.appear)));
            }
        }
    }

    /// A round dot of radius `r` at (`x`, `y`) in `area`, in the series' color.
    fn dot(&self, area: Bounds<Pixels>, x: f32, y: f32, r: f32, d: &Series, window: &mut Window) {
        let b = Bounds::new(
            area.origin + point(px(x - r), px(y - r)),
            size(px(r * 2.), px(r * 2.)),
        );
        window.paint_quad(fill(b, d.color).corner_radii(px(r)));
    }

    /// A scatter dot's radius: `size` scales its area between the smallest and the largest.
    pub(crate) fn radius(&self, i: usize) -> f32 {
        let (lo, hi) = (style::step(1).as_f32(), style::step(3).as_f32());
        let (Some((a, b)), Some(Some(v))) = (self.size_range, self.sizes.get(i)) else {
            return lo;
        };
        if *v <= 0.0 {
            return lo;
        }
        let t = if b > a {
            ((v - a) / (b - a)) as f32
        } else {
            1.
        };
        (lo * lo + t * (hi * hi - lo * lo)).sqrt()
    }
}
