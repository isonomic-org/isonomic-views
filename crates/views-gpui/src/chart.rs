// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The chart. One series of bars, a line or an area, and every pie, draw with the
//! library's charts, which show a value under the pointer. Several series, stacked bars
//! and areas, and scatter charts draw on a canvas from the library's plot parts: grid,
//! labels, lines and areas. A legend under the chart names the series, or a pie's slices.

use ui::{
    AnyElement, Context, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    SharedString, Styled, TestSupportExt, canvas,
    component::{
        chart::{AreaChart, BarChart, LineChart, PieChart},
        h_flex, v_flex,
    },
    div, px,
};
use views_ir::NodeId;
use views_runtime::{ChartData, FORMATS, Frame, Value, format_or_text, offered_colors};

use crate::{
    ViewPane,
    plot::{AREA_FILL, Mark, plot},
    style,
};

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
        let color = self.s(id, "color", frame);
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
    #[doc(hidden)]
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

/// The color of a pie's slice `i`: the chart's `colors` in turn, else the series colors.
fn slice_color(t: &style::Tokens, listed: &[&str], i: usize) -> Hsla {
    match listed {
        [] => style::series(t, i),
        l => style::palette(t, l[i % l.len()]),
    }
}
