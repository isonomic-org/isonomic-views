// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The canvas bar, line, area and scatter charts draw on, from the library's plot parts
//! (grid, labels, lines and areas): one series or several, stacked or not, bars up or
//! across, axis titles, gaps where a value is null, and the data drawing in the first time
//! it shows, from the theme's motion (at once while motion is reduced). The marks are in
//! `plot_marks.rs`, what is under the pointer in `plot_hit.rs`.

use ui::{
    App, Bounds, ElementId, Hsla, IntoElement, Pixels, SharedString, TextAlign, Window,
    component::plot::{
        Grid, Plot as Drawn, PlotAppear, PlotElement, PlotLabel,
        label::{TEXT_GAP, TEXT_HEIGHT, TEXT_SIZE, Text, measure_text_width},
    },
    point, px, size,
};
use views_expr::Locale;
use views_runtime::{ChartData, extent, num_text, share_of, span_extent, spans, tick_text, ticks};

use crate::{chart_hover::Painted, style};

/// About this many steps between grid lines.
const TICKS: usize = 4;
/// How much of an area's color its fill keeps.
pub(crate) const AREA_FILL: f32 = 0.3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    Bars,
    Lines,
    Areas,
    Dots,
    /// A heat map: a cell per record (row) and series (column), its color by its value.
    Cells,
}

/// One series ready to draw: its color, its values and, for bars and areas, where each
/// value's span starts and ends.
pub(crate) struct Series {
    pub(crate) label: SharedString,
    pub(crate) color: Hsla,
    pub(crate) values: Vec<Option<f64>>,
    pub(crate) spans: Vec<(f64, f64)>,
}

/// Everything the canvas draws, worked out before it paints.
pub(crate) struct Plot {
    pub(crate) mark: Mark,
    pub(crate) stacked: bool,
    /// Bars across, from the left, with the records down the side.
    pub(crate) horizontal: bool,
    pub(crate) labels: Vec<SharedString>,
    pub(crate) xs: Vec<Option<f64>>,
    pub(crate) series: Vec<Series>,
    /// The ticks along the value axis.
    pub(crate) y_ticks: Vec<f64>,
    /// A scatter chart's ticks along x.
    pub(crate) x_ticks: Vec<f64>,
    /// A scatter chart's `size` per record, and the lowest and highest of them.
    pub(crate) sizes: Vec<Option<f64>>,
    pub(crate) size_range: Option<(f64, f64)>,
    pub(crate) grid: Hsla,
    pub(crate) text: Hsla,
    pub(crate) background: Hsla,
    /// How values and a scatter chart's x values show, by format name.
    pub(crate) format: Option<String>,
    pub(crate) x_format: Option<String>,
    /// The titles of the category (or x) axis and of the value axis.
    pub(crate) x_title: Option<SharedString>,
    pub(crate) y_title: Option<SharedString>,
    /// How far the data has drawn in, from 0 to 1.
    pub(crate) appear: f32,
    /// The element the plot keeps its appear under, and where its last paint drew.
    pub(crate) id: Option<ElementId>,
    pub(crate) painted: Painted,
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
    } else if mark == Mark::Cells {
        // A heat map's two "ticks" are its lowest and highest value, its color range.
        let all = extent(
            data.series
                .iter()
                .flat_map(|s| s.values.iter().flatten().copied()),
        );
        let (lo, hi) = all.unwrap_or((0.0, 0.0));
        (vec![lo, hi], vec![])
    } else {
        let (lo, hi) = span_extent(&all);
        (ticks(lo, hi, TICKS), vec![])
    };
    let size_range = extent(data.sizes.iter().flatten().copied().filter(|s| *s > 0.0));
    Plot {
        mark,
        stacked,
        horizontal: false,
        sizes: data.sizes,
        size_range,
        labels: data.labels.into_iter().map(SharedString::from).collect(),
        xs: data.xs,
        series: data
            .series
            .into_iter()
            .zip(colors)
            .zip(all)
            .map(|((s, color), spans)| Series {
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
        x_title: None,
        y_title: None,
        appear: 1.,
        id: None,
        painted: Painted::default(),
        locale: Locale::english(),
    }
}

/// A tick's text: through the chart's format when it has one.
fn axis_text(v: f64, ticks: &[f64], format: Option<&str>, loc: &Locale) -> String {
    match format {
        Some(f) => num_text(v, Some(f), loc),
        None => tick_text(v, ticks),
    }
}

/// Where `v` sits between the first and last of `ticks`, from 0 to 1.
pub(crate) fn share(v: f64, ticks: &[f64]) -> f32 {
    let (lo, hi) = match ticks {
        [lo, .., hi] if hi > lo => (*lo, *hi),
        _ => return 0.5,
    };
    share_of(v, lo, hi).map_or(0.5, |at| at as f32)
}

/// Every k-th of `n` labels `widest` apart (with a gap) fits in bands `step` wide.
fn every(widest: f32, step: f32) -> usize {
    ((widest + TEXT_GAP * 4.) / step.max(1.)).ceil().max(1.) as usize
}

impl Plot {
    /// The category axis title, drawn above the plot when the categories run down the side,
    /// else under it; the value axis title takes the other place. A heat map's values are
    /// its colors, so its value title is by its scale, not here.
    fn titles(&self) -> (Option<&SharedString>, Option<&SharedString>) {
        if self.mark == Mark::Cells {
            (self.x_title.as_ref(), None)
        } else if self.across() {
            (self.x_title.as_ref(), self.y_title.as_ref())
        } else {
            (self.y_title.as_ref(), self.x_title.as_ref())
        }
    }

    /// Whether the records run down the side: bars across, and a heat map's rows.
    pub(crate) fn across(&self) -> bool {
        self.horizontal || self.mark == Mark::Cells
    }

    /// Paint the chart in `bounds`; the plot area inside its axis labels and titles.
    pub(crate) fn draw(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Bounds<Pixels> {
        let font = px(TEXT_SIZE);
        let (top_title, bottom_title) = self.titles();
        let top = if top_title.is_some() {
            TEXT_HEIGHT + TEXT_GAP * 2.
        } else {
            0.
        };
        let bottom = if bottom_title.is_some() {
            TEXT_HEIGHT + TEXT_GAP
        } else {
            0.
        };
        let value_text: Vec<SharedString> = (self.y_ticks.iter())
            .map(|v| axis_text(*v, &self.y_ticks, self.format.as_deref(), &self.locale).into())
            .collect();
        // Down the side: the value ticks, or across, the records' labels.
        let side: Vec<SharedString> = if self.across() {
            self.labels.clone()
        } else {
            value_text.clone()
        };
        let widest = (side.iter())
            .map(|t| measure_text_width(t, font, window))
            .fold(0., f32::max);
        let left = widest + TEXT_GAP * 3.;
        let w = (bounds.size.width.as_f32() - left).max(1.);
        let h = (bounds.size.height.as_f32() - TEXT_HEIGHT - TEXT_GAP - top - bottom).max(1.);
        let area = Bounds::new(bounds.origin + point(px(left), px(top)), size(px(w), px(h)));
        let mut labels: Vec<Text> = Vec::new();
        let under = top + h + TEXT_GAP;
        let below = |labels: &mut Vec<Text>, text: SharedString, at: f32, window: &mut Window| {
            let half = measure_text_width(&text, font, window) / 2.;
            let at = (left + at).clamp(left + half, left + (w - half).max(half));
            labels.push(
                Text::new(text, point(px(at), px(under)), self.text).align(TextAlign::Center),
            );
        };
        let beside = |labels: &mut Vec<Text>, text: SharedString, y: f32| {
            let at = (top + y - TEXT_SIZE / 2.).clamp(top, top + (h - TEXT_SIZE).max(0.));
            labels.push(
                Text::new(text, point(px(left - TEXT_GAP * 2.), px(at)), self.text)
                    .align(TextAlign::Right),
            );
        };

        let value_at = |v: f64| {
            if self.horizontal {
                w * share(v, &self.y_ticks)
            } else {
                h * (1. - share(v, &self.y_ticks))
            }
        };
        let mut grid = Grid::new().stroke(self.grid);
        let step = h / self.labels.len().max(1) as f32;
        let k = every(TEXT_HEIGHT - TEXT_GAP * 4., step);
        if self.mark == Mark::Cells {
            for (i, l) in self.labels.iter().enumerate().step_by(k) {
                beside(&mut labels, l.clone(), (i as f32 + 0.5) * step);
            }
            let col = w / self.series.len().max(1) as f32;
            let widest = (self.series.iter())
                .map(|s| measure_text_width(&s.label, font, window))
                .fold(0., f32::max);
            for (j, s) in self.series.iter().enumerate().step_by(every(widest, col)) {
                below(&mut labels, s.label.clone(), (j as f32 + 0.5) * col, window);
            }
        } else if self.horizontal {
            grid = grid.x(self.y_ticks.iter().map(|t| px(value_at(*t))));
            for (v, text) in self.y_ticks.iter().zip(value_text) {
                below(&mut labels, text, value_at(*v), window);
            }
            for (i, l) in self.labels.iter().enumerate().step_by(k) {
                beside(&mut labels, l.clone(), (i as f32 + 0.5) * step);
            }
        } else {
            grid = grid.y(self.y_ticks.iter().map(|t| px(value_at(*t))));
            for (v, text) in self.y_ticks.iter().zip(value_text) {
                beside(&mut labels, text, value_at(*v));
            }
            if self.mark == Mark::Dots {
                let x_of = |v: f64| w * share(v, &self.x_ticks);
                grid = grid.x(self.x_ticks.iter().map(|t| px(x_of(*t))));
                for v in &self.x_ticks {
                    let text = axis_text(*v, &self.x_ticks, self.x_format.as_deref(), &self.locale);
                    below(&mut labels, text.into(), x_of(*v), window);
                }
            } else {
                let step = w / self.labels.len().max(1) as f32;
                let widest = (self.labels.iter())
                    .map(|l| measure_text_width(l, font, window))
                    .fold(0., f32::max);
                // Every k-th label, so that none runs into the next.
                for (i, l) in self.labels.iter().enumerate().step_by(every(widest, step)) {
                    let at = left + (i as f32 + 0.5) * step;
                    labels.push(
                        Text::new(l.clone(), point(px(at), px(under)), self.text)
                            .align(TextAlign::Center),
                    );
                }
            }
        }
        if self.mark != Mark::Cells {
            grid.paint(&area, window);
        }
        if let Some(t) = top_title {
            labels.push(Text::new(t.clone(), point(px(0.), px(0.)), self.text));
        }
        if let Some(t) = bottom_title {
            let at = point(px(left + w / 2.), px(under + TEXT_HEIGHT + TEXT_GAP));
            labels.push(Text::new(t.clone(), at, self.text).align(TextAlign::Center));
        }
        PlotLabel::new(labels).paint(&bounds, window, cx);
        self.marks(area, window);
        area
    }
}

impl Drawn for Plot {
    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let area = self.draw(bounds, window, cx);
        self.painted.set(Some((bounds.origin, area)));
    }

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
    }

    /// The pointer and the keyboard are the chart's own (see `chart_hover.rs`).
    fn interactive(&self) -> bool {
        false
    }

    fn appear(&mut self, appear: PlotAppear, _: &mut Window, _: &mut App) {
        self.appear = appear.progress();
    }

    fn appear_generation(&self) -> Option<u64> {
        self.id.as_ref().map(|_| 0)
    }
}

impl IntoElement for Plot {
    type Element = PlotElement<Self>;

    fn into_element(self) -> Self::Element {
        PlotElement::new(self)
    }
}

#[cfg(test)]
mod tests;
