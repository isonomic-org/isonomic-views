// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The chart. One series of bars, a line or an area, and every pie, draw with the
//! library's charts, which show a value under the pointer. Several series, stacked bars
//! and areas, and scatter charts draw on a canvas from the library's plot parts: grid,
//! labels, lines and areas. A legend under the chart names the series, or a pie's slices.

use ui::{
    AnyElement, App, Bounds, Context, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, Pixels, SharedString, Styled, TestSupportExt, TextAlign, Window, canvas,
    component::{
        chart::{AreaChart, BarChart, LineChart, PieChart},
        h_flex,
        plot::{
            Grid, PlotLabel,
            label::{TEXT_GAP, TEXT_HEIGHT, TEXT_SIZE, Text, measure_text_width},
            shape::{Area, Line},
        },
        v_flex,
    },
    div, fill, point, px, size,
};
use views_ir::NodeId;
use views_runtime::{
    ChartData, FORMATS, Frame, Value, extent, format_or_text, offered_colors, span_extent, spans,
    tick_text, ticks,
};

use crate::{ViewPane, style};

/// About this many steps between grid lines.
const TICKS: usize = 4;
/// The share of a band its bars fill.
const BAND: f32 = 0.8;
/// How much of an area's color its fill keeps.
const AREA_FILL: f32 = 0.3;
/// A pie's radius, as a share of the chart's height.
const PIE_RADIUS: f32 = 0.42;
/// A donut's hole, as a share of its radius.
const DONUT_HOLE: f32 = 0.6;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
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
struct Plot {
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
    format: Option<String>,
    x_format: Option<String>,
}

impl ViewPane {
    pub(crate) fn chart(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let rows: Vec<Value> = self
            .rt
            .eval(id, "data", frame)
            .as_list()
            .unwrap_or(&[])
            .iter()
            .take(self.rt.limits().max_list)
            .cloned()
            .collect();
        let x = self.s(id, "x", frame).unwrap_or_default();
        let mut data = views_runtime::chart_data(&rows, &x, &self.rt.eval(id, "y", frame));
        let kind = self.s(id, "type", frame).unwrap_or_default();
        let format = self
            .s(id, "format", frame)
            .filter(|f| FORMATS.contains(&f.as_str()));
        let x_format = self
            .s(id, "xFormat", frame)
            .filter(|f| FORMATS.contains(&f.as_str()));
        if x_format.is_some() && kind != "scatter" {
            data.labels = (rows.iter())
                .map(|r| format_or_text(&r.field(&x), x_format.as_deref()))
                .collect();
        }
        let listed = if self.rt.has(id, "colors") {
            offered_colors(&self.rt.eval(id, "colors", frame))
        } else {
            vec![]
        };
        let several = data.series.len() > 1;
        let one = self
            .s(id, "color", frame)
            .map_or(theme.chart[0], |c| style::palette(&theme, &c));
        let colors: Vec<Hsla> = data
            .series
            .iter()
            .enumerate()
            .map(|(i, s)| match (&s.color, listed.get(i)) {
                (Some(c), _) => style::palette(&theme, c),
                (None, Some(c)) => style::palette(&theme, c),
                (None, _) if several => style::series(&theme, i),
                (None, _) => one,
            })
            .collect();
        let spark = kind == "sparkline";
        let h = match self.s(id, "height", frame) {
            Some(word) => views_catalog::size_px(&word),
            None if spark => style::sparkline_height().as_f32(),
            None => views_catalog::size_px("md"),
        };
        let round = matches!(kind.as_str(), "pie" | "donut");
        let legend = if spark {
            false
        } else if self.rt.has(id, "legend") {
            self.flag(id, "legend", frame)
        } else {
            several && !round
        };
        let stacked = self.flag(id, "stacked", frame) && matches!(kind.as_str(), "bar" | "area");

        // A pie's legend names its slices; any other names its series.
        let keys: Vec<(Hsla, String)> = if round {
            (data.labels.iter().cloned().enumerate())
                .map(|(i, l)| (slice_color(&theme, &listed, i), l))
                .collect()
        } else {
            (colors.iter().copied())
                .zip(data.series.iter().map(|s| s.label.clone()))
                .collect()
        };
        let mut note = format!("{} points", data.labels.len());
        if several {
            note.push_str(&format!(", {} series", data.series.len()));
        }
        if stacked {
            note.push_str(", stacked");
        }
        if legend && !keys.is_empty() {
            let names: Vec<&str> = keys.iter().map(|k| k.1.as_str()).collect();
            note.push_str(&format!(": {}", names.join(", ")));
        }
        self.note(id, frame, &note);

        let mark = match kind.as_str() {
            "line" => Mark::Lines,
            "area" => Mark::Areas,
            "scatter" => Mark::Dots,
            _ => Mark::Bars,
        };
        let fmt = format.clone();
        let value_text = move |v: f64| format_or_text(&Value::Num(v), fmt.as_deref());
        let chart = if spark {
            crate::spark::sparkline(&data, colors)
        } else if round {
            let colors: Vec<Hsla> = (0..data.labels.len())
                .map(|i| slice_color(&theme, &listed, i))
                .collect();
            pie(&data, colors, h, kind == "donut", value_text)
        } else if several || stacked || mark == Mark::Dots {
            let mut plot = plot(data, colors, mark, stacked, &theme);
            plot.format = format;
            plot.x_format = x_format;
            canvas(
                |_, _, _| (),
                move |bounds, _, window, cx| plot.paint(bounds, window, cx),
            )
            .size_full()
            .into_any_element()
        } else {
            single(
                &data,
                mark,
                colors.first().copied().unwrap_or(one),
                value_text,
            )
        };

        let mut e = v_flex().w_full().gap_2();
        if let Some(l) = self.s(id, "label", frame) {
            e = e.child(div().text_sm().font_weight(FontWeight::MEDIUM).child(l));
        }
        e = e.child(div().w_full().h(px(h)).child(chart));
        if legend && !keys.is_empty() {
            e = e.child(
                h_flex()
                    .flex_wrap()
                    .gap_x_3()
                    .gap_y_1()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .children(keys.into_iter().enumerate().map(|(i, (color, label))| {
                        h_flex()
                            .id(self.chart_key_id(id, frame, i))
                            .gap_1()
                            .items_center()
                            .child(div().size(style::step(2)).rounded(style::round()).bg(color))
                            .child(label)
                            .test_support()
                    })),
            );
        }
        e.into_any_element()
    }

    /// The element ID of the legend's entry `i`. For tests.
    pub fn chart_key_id(&self, id: NodeId, frame: &Frame, i: usize) -> ui::ElementId {
        self.eid_as(&format!("lg{i}-"), id, frame)
    }
}

/// One series with the library's charts.
fn single(
    data: &ChartData,
    mark: Mark,
    color: Hsla,
    text: impl Fn(f64) -> String + 'static,
) -> AnyElement {
    let tip = move |_: &(SharedString, f64), v: f64| SharedString::from(text(v));
    let points: Vec<(SharedString, f64)> = data
        .labels
        .iter()
        .zip(
            data.series
                .first()
                .map(|s| s.values.as_slice())
                .unwrap_or(&[]),
        )
        .map(|(l, v)| (SharedString::from(l.clone()), v.unwrap_or(0.0)))
        .collect();
    match mark {
        Mark::Lines => LineChart::new(points)
            .appear(false)
            .x(|p| p.0.clone())
            .y(|p| p.1)
            .stroke(color)
            .tooltip_value(tip)
            .into_any_element(),
        Mark::Areas => AreaChart::new(points)
            .appear(false)
            .x(|p| p.0.clone())
            .y(|p| p.1)
            .stroke(color)
            .fill(color.opacity(AREA_FILL))
            .tooltip_value(move |p, _, v| tip(p, v))
            .into_any_element(),
        _ => BarChart::new(points)
            .appear(false)
            .band(|p| p.0.clone())
            .value(|p| p.1)
            .fill(move |_, _, _, _| color)
            .tooltip_value(tip)
            .into_any_element(),
    }
}

/// A pie or a donut of the first series.
fn pie(
    data: &ChartData,
    colors: Vec<Hsla>,
    h: f32,
    donut: bool,
    text: impl Fn(f64) -> String + 'static,
) -> AnyElement {
    let slices: Vec<(usize, f64)> = data
        .series
        .first()
        .map(|s| {
            s.values
                .iter()
                .map(|v| v.unwrap_or(0.0))
                .enumerate()
                .collect()
        })
        .unwrap_or_default();
    let mut c = PieChart::new(slices)
        .appear(false)
        .value(|p| p.1 as f32)
        .color(move |p| colors.get(p.0).copied().unwrap_or_default())
        .tooltip_value(move |_, v, _| SharedString::from(text(v as f64)))
        .outer_radius(h * PIE_RADIUS);
    if donut {
        c = c.inner_radius_ratio(DONUT_HOLE);
    }
    c.into_any_element()
}

fn plot(data: ChartData, colors: Vec<Hsla>, mark: Mark, stacked: bool, t: &style::Tokens) -> Plot {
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

/// The color of a pie's slice `i`: the chart's `colors` in turn, else the series colors.
fn slice_color(t: &style::Tokens, listed: &[&str], i: usize) -> Hsla {
    match listed {
        [] => style::series(t, i),
        l => style::palette(t, l[i % l.len()]),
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
    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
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
