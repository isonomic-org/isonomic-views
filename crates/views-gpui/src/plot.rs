// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The canvas charts draw: several series, stacked bars and areas, and scatter charts, from
//! the library's plot parts (grid, labels, lines and areas).

use ui::{
    App, Bounds, Hsla, Pixels, Point, SharedString, Size, TextAlign, Window,
    component::plot::{
        Grid, PlotLabel,
        label::{TEXT_GAP, TEXT_HEIGHT, TEXT_SIZE, Text, measure_text_width},
        shape::{Area, Line},
    },
    fill, point, px, size,
};
use views_expr::Locale;
use views_runtime::{
    ChartData, Value, extent, format_or_text_in, span_extent, spans, tick_text, ticks,
};

use crate::style;

/// About this many steps between grid lines.
const TICKS: usize = 4;
/// The share of a band its bars fill.
const BAND: f32 = 0.8;
/// How much of a scatter dot's color it keeps, so where many lie on one another shows.
const DOT_FILL: f32 = 0.7;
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
    label: SharedString,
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
    /// A scatter chart's `size` per record, and the lowest and highest of them.
    sizes: Vec<Option<f64>>,
    size_range: Option<(f64, f64)>,
    grid: Hsla,
    text: Hsla,
    background: Hsla,
    /// How values and a scatter chart's x values show, by format name.
    pub(crate) format: Option<String>,
    pub(crate) x_format: Option<String>,
    /// The pane's locale: the canvas paints after every pane has drawn, so it keeps its own.
    pub(crate) locale: Locale,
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
    let size_range = extent(data.sizes.iter().flatten().copied().filter(|s| *s > 0.0));
    Plot {
        mark,
        stacked,
        sizes: data.sizes,
        size_range,
        labels: data.labels.into_iter().map(SharedString::from).collect(),
        xs: data.xs,
        series: data
            .series
            .into_iter()
            .zip(colors)
            .zip(all)
            .map(|((s, color), spans)| Drawn {
                label: s.label.into(),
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
        locale: Locale::english(),
    }
}

/// A tick's text: through the chart's format when it has one.
fn axis_text(v: f64, ticks: &[f64], format: Option<&str>, loc: &Locale) -> String {
    match format {
        Some(f) => format_or_text_in(&Value::Num(v), Some(f), loc),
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
    /// Paint the chart in `bounds`; the plot area inside its axis labels.
    pub(crate) fn paint(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Bounds<Pixels> {
        let font = px(TEXT_SIZE);
        let y_text: Vec<SharedString> = (self.y_ticks.iter())
            .map(|v| axis_text(*v, &self.y_ticks, self.format.as_deref(), &self.locale).into())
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
                    axis_text(*v, &self.x_ticks, self.x_format.as_deref(), &self.locale).into();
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
        area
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
        for d in &self.series {
            for (i, (xv, yv)) in self.xs.iter().zip(&d.values).enumerate() {
                let (Some(xv), Some(yv)) = (xv, yv) else {
                    continue;
                };
                let r = self.radius(i);
                window.paint_quad(
                    fill(
                        Bounds::new(
                            area.origin + point(px(x(*xv) - r), px(y(*yv) - r)),
                            size(px(r * 2.), px(r * 2.)),
                        ),
                        d.color.opacity(DOT_FILL),
                    )
                    .corner_radii(px(r)),
                );
            }
        }
    }
}

/// The point under the pointer: the record, where the crosshair stands, and a dot per
/// series that has a value there (its place among the drawn series, and its height).
pub(crate) struct Hit {
    pub(crate) index: usize,
    pub(crate) x: f32,
    pub(crate) dots: Vec<(usize, f32)>,
}

impl Plot {
    /// A scatter dot's radius: `size` scales its area between the smallest and the largest.
    fn radius(&self, i: usize) -> f32 {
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

    /// What is under `at`, a point in a plot area of `size`. Along bars, lines and areas
    /// that is the record whose band `at` is in; in a scatter chart, the dot nearest to it
    /// within a hit radius.
    pub(crate) fn hit(&self, at: Point<Pixels>, area: Size<Pixels>) -> Option<Hit> {
        let (w, h) = (area.width.as_f32(), area.height.as_f32());
        let (ax, ay) = (at.x.as_f32(), at.y.as_f32());
        if !(0. ..=w).contains(&ax) || !(0. ..=h).contains(&ay) {
            return None;
        }
        let y = |v: f64| h * (1. - share(v, &self.y_ticks));
        if self.mark == Mark::Dots {
            let x = |v: f64| w * share(v, &self.x_ticks);
            let reach = style::step(3).as_f32();
            let mut best: Option<(f32, usize, usize, f32, f32)> = None;
            for (s, d) in self.series.iter().enumerate() {
                for (i, (xv, yv)) in self.xs.iter().zip(&d.values).enumerate() {
                    let (Some(xv), Some(yv)) = (xv, yv) else {
                        continue;
                    };
                    let (px_, py_) = (x(*xv), y(*yv));
                    let far = (px_ - ax).hypot(py_ - ay);
                    if far <= reach.max(self.radius(i)) && best.is_none_or(|b| far < b.0) {
                        best = Some((far, s, i, px_, py_));
                    }
                }
            }
            let (_, s, i, px_, py_) = best?;
            return Some(Hit {
                index: i,
                x: px_,
                dots: vec![(s, py_)],
            });
        }
        let n = self.labels.len();
        if n == 0 {
            return None;
        }
        let step = self.step(w);
        let i = ((ax / step) as usize).min(n - 1);
        let dots = (self.series.iter().enumerate())
            .filter_map(|(s, d)| {
                let v = (*d.values.get(i)?)?;
                let top = match self.mark {
                    Mark::Lines => v,
                    _ if self.stacked => d.spans.get(i)?.1,
                    _ => v,
                };
                Some((s, y(top)))
            })
            .collect();
        Some(Hit {
            index: i,
            x: (i as f32 + 0.5) * step,
            dots,
        })
    }

    /// The tooltip's title and rows (color, name, value) for `hit`.
    pub(crate) fn tip(&self, hit: &Hit) -> (String, Vec<(Hsla, String, String)>) {
        let text = |v: f64, f: Option<&str>| format_or_text_in(&Value::Num(v), f, &self.locale);
        let fmt = self.format.as_deref();
        if self.mark == Mark::Dots {
            let Some(&(s, _)) = hit.dots.first() else {
                return (String::new(), vec![]);
            };
            let d = &self.series[s];
            let mut rows = Vec::new();
            if let Some(Some(x)) = self.xs.get(hit.index) {
                rows.push((d.color, "x".into(), text(*x, self.x_format.as_deref())));
            }
            if let Some(Some(y)) = d.values.get(hit.index) {
                rows.push((d.color, "y".into(), text(*y, fmt)));
            }
            if let Some(Some(z)) = self.sizes.get(hit.index) {
                rows.push((d.color, "size".into(), text(*z, None)));
            }
            return (d.label.to_string(), rows);
        }
        let rows = (hit.dots.iter())
            .filter_map(|(s, _)| {
                let d = &self.series[*s];
                let v = (*d.values.get(hit.index)?)?;
                Some((d.color, d.label.to_string(), text(v, fmt)))
            })
            .collect();
        let title = self.labels.get(hit.index).map(|l| l.to_string());
        (title.unwrap_or_default(), rows)
    }

    /// The color of the series drawn `s`-th.
    pub(crate) fn color(&self, s: usize) -> Hsla {
        self.series.get(s).map(|d| d.color).unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "plot_tests.rs"]
mod tests;
