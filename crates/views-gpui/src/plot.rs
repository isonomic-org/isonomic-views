// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The canvas charts draw: several series, stacked bars and areas, and scatter charts, from
//! the library's plot parts (grid, labels, lines and areas).

use ui::{
    App, Bounds, Hsla, Pixels, SharedString, TextAlign, Window,
    component::plot::{
        Grid, PlotLabel,
        label::{TEXT_GAP, TEXT_HEIGHT, TEXT_SIZE, Text, measure_text_width},
        shape::{Area, Line},
    },
    fill, point, px, size,
};
use views_runtime::{
    ChartData, Value, extent, format_or_text, span_extent, spans, tick_text, ticks,
};

use crate::style;

/// About this many steps between grid lines.
const TICKS: usize = 4;
/// The share of a band its bars fill.
const BAND: f32 = 0.8;
/// How much of an area's color its fill keeps.
pub(crate) const AREA_FILL: f32 = 0.3;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    Bars,
    Lines,
    Areas,
    Dots,
}

/// One series ready to draw: its color, its values and, for bars and areas, where each
/// value's span starts and ends.
struct Drawn {
    color: Hsla,
    values: Vec<Option<f64>>,
    spans: Vec<(f64, f64)>,
}

/// Everything the canvas draws, worked out before it paints.
pub(crate) struct Plot {
    mark: Mark,
    stacked: bool,
    labels: Vec<SharedString>,
    xs: Vec<Option<f64>>,
    series: Vec<Drawn>,
    y_ticks: Vec<f64>,
    /// A scatter chart's ticks along x.
    x_ticks: Vec<f64>,
    grid: Hsla,
    text: Hsla,
    background: Hsla,
    /// How values and a scatter chart's x values show, by format name.
    pub(crate) format: Option<String>,
    pub(crate) x_format: Option<String>,
}

pub(crate) fn plot(
    data: ChartData,
    colors: Vec<Hsla>,
    mark: Mark,
    stacked: bool,
    t: &style::Tokens,
) -> Plot {
    let all = spans(&data.series, stacked);
    let (y_ticks, x_ticks) = if mark == Mark::Dots {
        let ys = extent(
            data.series
                .iter()
                .flat_map(|s| s.values.iter().flatten().copied()),
        );
        let xs = extent(data.xs.iter().flatten().copied());
        let (ylo, yhi) = ys.unwrap_or((0.0, 0.0));
        let (xlo, xhi) = xs.unwrap_or((0.0, 0.0));
        (ticks(ylo, yhi, TICKS), ticks(xlo, xhi, TICKS))
    } else {
        let (lo, hi) = span_extent(&all);
        (ticks(lo, hi, TICKS), vec![])
    };
    Plot {
        mark,
        stacked,
        labels: data.labels.into_iter().map(SharedString::from).collect(),
        xs: data.xs,
        series: data
            .series
            .into_iter()
            .zip(colors)
            .zip(all)
            .map(|((s, color), spans)| Drawn {
                color,
                values: s.values,
                spans,
            })
            .collect(),
        y_ticks,
        x_ticks,
        grid: t.chart_grid,
        text: t.muted_foreground,
        background: t.background,
        format: None,
        x_format: None,
    }
}

/// A tick's text: through the chart's format when it has one.
fn axis_text(v: f64, ticks: &[f64], format: Option<&str>) -> String {
    match format {
        Some(f) => format_or_text(&Value::Num(v), Some(f)),
        None => tick_text(v, ticks),
    }
}

/// Where `v` sits between the first and last of `ticks`, from 0 to 1.
fn share(v: f64, ticks: &[f64]) -> f32 {
    let (lo, hi) = match ticks {
        [lo, .., hi] if hi > lo => (*lo, *hi),
        _ => return 0.5,
    };
    // Halves first: a range from the lowest to the highest number still divides.
    let at = (v / 2. - lo / 2.) / (hi / 2. - lo / 2.);
    if at.is_finite() { at as f32 } else { 0.5 }
}

impl Plot {
    pub(crate) fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let font = px(TEXT_SIZE);
        let y_text: Vec<SharedString> = (self.y_ticks.iter())
            .map(|v| axis_text(*v, &self.y_ticks, self.format.as_deref()).into())
            .collect();
        let widest = y_text
            .iter()
            .map(|t| measure_text_width(t, font, window))
            .fold(0., f32::max);
        let left = widest + TEXT_GAP * 3.;
        let w = (bounds.size.width.as_f32() - left).max(1.);
        let h = (bounds.size.height.as_f32() - TEXT_HEIGHT - TEXT_GAP).max(1.);
        let area = Bounds::new(bounds.origin + point(px(left), px(0.)), size(px(w), px(h)));
        let y = |v: f64| h * (1. - share(v, &self.y_ticks));
        let dots = self.mark == Mark::Dots;
        let x_of = |v: f64| w * share(v, &self.x_ticks);

        let mut grid = Grid::new()
            .y(self.y_ticks.iter().map(|t| px(y(*t))))
            .stroke(self.grid);
        if dots {
            grid = grid.x(self.x_ticks.iter().map(|t| px(x_of(*t))));
        }
        grid.paint(&area, window);

        let mut labels: Vec<Text> = (self.y_ticks.iter().zip(y_text))
            .map(|(v, text)| {
                let top = (y(*v) - TEXT_SIZE / 2.).clamp(0., (h - TEXT_SIZE).max(0.));
                Text::new(text, point(px(left - TEXT_GAP * 2.), px(top)), self.text)
                    .align(TextAlign::Right)
            })
            .collect();
        let under = h + TEXT_GAP;
        if dots {
            for v in &self.x_ticks {
                let text: SharedString =
                    axis_text(*v, &self.x_ticks, self.x_format.as_deref()).into();
                let half = measure_text_width(&text, font, window) / 2.;
                let at = (left + x_of(*v)).clamp(left + half, left + (w - half).max(half));
                labels.push(
                    Text::new(text, point(px(at), px(under)), self.text).align(TextAlign::Center),
                );
            }
        } else {
            let n = self.labels.len().max(1);
            let step = w / n as f32;
            let widest = (self.labels.iter())
                .map(|l| measure_text_width(l, font, window))
                .fold(0., f32::max);
            // Every k-th label, so that none runs into the next.
            let k = ((widest + TEXT_GAP * 4.) / step).ceil().max(1.) as usize;
            for (i, l) in self.labels.iter().enumerate().step_by(k) {
                let at = left + (i as f32 + 0.5) * step;
                labels.push(
                    Text::new(l.clone(), point(px(at), px(under)), self.text)
                        .align(TextAlign::Center),
                );
            }
        }
        PlotLabel::new(labels).paint(&bounds, window, cx);

        match self.mark {
            Mark::Bars => self.bars(area, w, &y, window),
            Mark::Lines => self.lines(area, w, &y, window),
            Mark::Areas => self.areas(area, w, &y, window),
            Mark::Dots => self.dots(area, &x_of, &y, window),
        }
    }

    fn step(&self, w: f32) -> f32 {
        w / self.labels.len().max(1) as f32
    }

    fn bars(&self, area: Bounds<Pixels>, w: f32, y: &dyn Fn(f64) -> f32, window: &mut Window) {
        let step = self.step(w);
        let group = (step * BAND).min(style::size(16).as_f32());
        let k = if self.stacked {
            1
        } else {
            self.series.len().max(1)
        };
        let bar = group / k as f32;
        for (s, d) in self.series.iter().enumerate() {
            let at = if self.stacked { 0. } else { s as f32 * bar };
            for (i, &(a, b)) in d.spans.iter().enumerate() {
                let (top, bottom) = (y(a.max(b)), y(a.min(b)));
                let x0 = (i as f32 + 0.5) * step - group / 2. + at;
                // A hair between the bars of a group.
                let gap = if k > 1 {
                    style::hairline().as_f32()
                } else {
                    0.
                };
                window.paint_quad(fill(
                    Bounds::new(
                        area.origin + point(px(x0 + gap / 2.), px(top)),
                        size(px((bar - gap).max(0.)), px(bottom - top)),
                    ),
                    d.color,
                ));
            }
        }
    }

    fn lines(&self, area: Bounds<Pixels>, w: f32, y: &dyn Fn(f64) -> f32, window: &mut Window) {
        let step = self.step(w);
        for d in &self.series {
            let points: Vec<(f32, f32)> = (d.values.iter().enumerate())
                .filter_map(|(i, v)| Some(((i as f32 + 0.5) * step, y((*v)?))))
                .collect();
            Line::new()
                .data(points)
                .x(|p| Some(p.0))
                .y(|p| Some(p.1))
                .stroke(d.color)
                .stroke_width(style::ring())
                .paint(&area, window);
        }
    }

    fn areas(&self, area: Bounds<Pixels>, w: f32, y: &dyn Fn(f64) -> f32, window: &mut Window) {
        let step = self.step(w);
        let base = y(0.0);
        // Stacked, the highest band is painted first and each lower one over it, in a
        // color that hides what it covers.
        let order: Vec<&Drawn> = if self.stacked {
            self.series.iter().rev().collect()
        } else {
            self.series.iter().collect()
        };
        for d in order {
            let points: Vec<(f32, f32)> = (d.spans.iter().enumerate())
                .map(|(i, &(_, top))| ((i as f32 + 0.5) * step, y(top)))
                .collect();
            let tint = d.color.opacity(AREA_FILL);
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

    fn dots(
        &self,
        area: Bounds<Pixels>,
        x: &dyn Fn(f64) -> f32,
        y: &dyn Fn(f64) -> f32,
        window: &mut Window,
    ) {
        let r = style::step(1).as_f32();
        for d in &self.series {
            for (xv, yv) in self.xs.iter().zip(&d.values) {
                let (Some(xv), Some(yv)) = (xv, yv) else {
                    continue;
                };
                window.paint_quad(
                    fill(
                        Bounds::new(
                            area.origin + point(px(x(*xv) - r), px(y(*yv) - r)),
                            size(px(r * 2.), px(r * 2.)),
                        ),
                        d.color,
                    )
                    .corner_radii(px(r)),
                );
            }
        }
    }
}
