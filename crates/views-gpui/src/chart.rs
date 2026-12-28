// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The chart. One series of bars, a line or an area, and every pie, draw with the
//! library's charts, which show a value under the pointer. Several series, stacked bars
//! and areas, and scatter charts draw on a canvas from the library's plot parts: grid,
//! labels, lines and areas, with a crosshair and the values under the pointer (see
//! `chart_hover.rs`). A legend under the chart names the series, or a pie's slices; a press
//! on an entry hides or shows it. Records the chart cannot draw are left out with one
//! warning, and a chart with nothing to draw says so.

use ui::{
    AnyElement, Context, FontWeight, Hsla, IntoElement, ParentElement, SharedString, Styled,
    component::{
        chart::{AreaChart, BarChart, LineChart, PieChart},
        v_flex,
    },
    div, px,
};
use views_ir::NodeId;
use views_runtime::{ChartData, FORMATS, Frame, Value, format_or_text_in, offered_colors};

use crate::{
    ViewPane,
    plot::{AREA_FILL, Mark, plot},
    style,
};

/// More records than this label only [`FEW_LABELS`] of them along x.
const MANY_LABELS: usize = 12;
const FEW_LABELS: usize = 6;
/// A pie's radius, as a share of the chart's height.
const PIE_RADIUS: f32 = 0.42;
/// A donut's hole, as a share of its radius.
const DONUT_HOLE: f32 = 0.6;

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
        if kind == "scatter"
            && let Some(size) = self.s(id, "size", frame)
        {
            data.sizes = views_runtime::sizes_of(&rows, &size);
        }
        let format = self
            .s(id, "format", frame)
            .filter(|f| FORMATS.contains(&f.as_str()));
        let x_format = self
            .s(id, "xFormat", frame)
            .filter(|f| FORMATS.contains(&f.as_str()));
        if x_format.is_some() && kind != "scatter" {
            data.labels = (rows.iter())
                .map(|r| format_or_text_in(&r.field(&x), x_format.as_deref(), &self.rt.locale()))
                .collect();
        }
        let tidied = views_runtime::tidy(&mut data, &rows, &kind);
        let problem = tidied.problem().map(|m| (m, DATA_HINT.to_string()));
        self.rt.checked_found(id, "data", frame, problem);
        let listed = if self.rt.has(id, "colors") {
            offered_colors(&self.rt.eval(id, "colors", frame))
        } else {
            vec![]
        };
        let several = data.series.len() > 1;
        let color = self.palette_word(id, "color", frame);
        let colors: Vec<Hsla> = data
            .series
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let own = s.color.as_deref();
                let listed = listed.get(i).copied();
                match views_runtime::series_color(own, listed, color.as_deref(), several) {
                    Some(c) => style::palette(&theme, c),
                    None => style::series(&theme, i),
                }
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

        let key = self.key(id, frame);
        let hidden = (self.charts.get(&key))
            .map(|c| c.hidden.clone())
            .unwrap_or_default();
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
        let empty = views_runtime::chart_is_empty(&data, &kind);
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
            let off: Vec<&str> = (keys.iter().enumerate())
                .filter(|(i, _)| hidden.contains(i))
                .map(|(_, k)| k.1.as_str())
                .collect();
            if !off.is_empty() {
                note.push_str(&format!(" ({} hidden)", off.join(", ")));
            }
        }
        if empty {
            note = crate::reader::word("chart.empty").to_string();
        }
        self.note(id, frame, &note);
        let legend = legend && !empty;
        // What the reader hid in the legend is not drawn, and the axis fits what is left.
        let slice_colors: Vec<Hsla> = (0..data.labels.len())
            .map(|i| slice_color(&theme, &listed, i))
            .collect();
        let (data, colors, slice_colors) = shown_only(data, colors, slice_colors, &hidden, round);
        let all_hidden = !empty
            && legend
            && hidden.len() >= keys.len()
            && (0..keys.len()).all(|i| hidden.contains(&i));

        let mark = match kind.as_str() {
            "line" => Mark::Lines,
            "area" => Mark::Areas,
            "scatter" => Mark::Dots,
            _ => Mark::Bars,
        };
        let fmt = format.clone();
        // The pane's own locale: a pie's labels may be written while it paints.
        let loc = self.rt.locale();
        let value_text = move |v: f64| format_or_text_in(&Value::Num(v), fmt.as_deref(), &loc);
        // A chart with no data shows the empty state; a sparkline or an xs chart is too
        // small for one and says so in a line.
        let chart = if empty && !spark && h >= views_catalog::size_px("sm") {
            let icon = match kind.as_str() {
                "line" | "area" | "scatter" => "chart-line",
                "pie" | "donut" => "chart-pie",
                _ => "chart-bar",
            };
            div()
                .size_full()
                .flex()
                .items_center()
                .overflow_hidden()
                .child(self.auto_empty(
                    id,
                    frame,
                    crate::reader::word("chart.empty").to_string(),
                    icon,
                    cx,
                ))
                .into_any_element()
        } else if empty || all_hidden {
            let text = crate::reader::word(if empty { "chart.empty" } else { "chart.hidden" });
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(theme.muted_foreground)
                .child(text)
                .into_any_element()
        } else if spark {
            crate::spark::sparkline(&data, colors)
        } else if round {
            pie(&data, slice_colors, h, kind == "donut", value_text)
        } else if several || stacked || mark == Mark::Dots {
            let mut plot = plot(data, colors, mark, stacked, &theme);
            plot.format = format;
            plot.x_format = x_format;
            plot.locale = self.rt.locale();
            self.hovered_plot(id, frame, plot, cx)
        } else {
            single(
                &data,
                mark,
                colors.first().copied().unwrap_or(theme.chart[0]),
                value_text,
            )
        };

        let mut e = v_flex().w_full().gap_2();
        if let Some(l) = self.s(id, "label", frame) {
            e = e.child(div().text_sm().font_weight(FontWeight::MEDIUM).child(l));
        }
        e = e.child(div().w_full().h(px(h)).child(chart));
        if legend && !keys.is_empty() {
            e = e.child(self.legend(id, frame, keys, &hidden, cx));
        }
        e.into_any_element()
    }
}

/// The hint of the warning on records a chart cannot draw.
const DATA_HINT: &str = "give each record a number in the y field (and in x, for a scatter \
                         chart); a pie takes no value below zero";

/// `data` and its colors without what the reader hid: series, or a pie's slices.
fn shown_only(
    mut data: ChartData,
    colors: Vec<Hsla>,
    slices: Vec<Hsla>,
    hidden: &std::collections::BTreeSet<usize>,
    round: bool,
) -> (ChartData, Vec<Hsla>, Vec<Hsla>) {
    let keep = |i: &usize| !hidden.contains(i);
    if round {
        if let Some(s) = data.series.first_mut() {
            for (i, v) in s.values.iter_mut().enumerate() {
                if !keep(&i) {
                    *v = None;
                }
            }
        }
        return (data, colors, slices);
    }
    let colors = (colors.into_iter().enumerate())
        .filter(|(i, _)| keep(i))
        .map(|(_, c)| c)
        .collect();
    let mut i = 0;
    data.series.retain(|_| {
        i += 1;
        keep(&(i - 1))
    });
    (data, colors, slices)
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
    // Past a dozen records, a few labels spread from the first to the last, so that a long
    // run of them on a narrow pane does not overlap.
    let few = points.len() > MANY_LABELS;
    match mark {
        Mark::Lines => {
            let c = LineChart::new(points)
                .appear(false)
                .x(|p| p.0.clone())
                .y(|p| p.1)
                .stroke(color)
                .tooltip_value(tip);
            if few { c.x_tick_count(FEW_LABELS) } else { c }.into_any_element()
        }
        Mark::Areas => {
            let c = AreaChart::new(points)
                .appear(false)
                .x(|p| p.0.clone())
                .y(|p| p.1)
                .stroke(color)
                .fill(color.opacity(AREA_FILL))
                .tooltip_value(move |p, _, v| tip(p, v));
            if few { c.x_tick_count(FEW_LABELS) } else { c }.into_any_element()
        }
        _ => {
            let c = BarChart::new(points)
                .appear(false)
                .band(|p| p.0.clone())
                .value(|p| p.1)
                .fill(move |_, _, _, _| color)
                .tooltip_value(tip);
            if few {
                c.band_tick_count(FEW_LABELS)
            } else {
                c
            }
            .into_any_element()
        }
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
                .enumerate()
                .filter_map(|(i, v)| Some((i, (*v)?)))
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

/// The color of a pie's slice `i`: the chart's `colors` in turn, else the series colors.
fn slice_color(t: &style::Tokens, listed: &[&str], i: usize) -> Hsla {
    match listed {
        [] => style::series(t, i),
        l => style::palette(t, l[i % l.len()]),
    }
}
