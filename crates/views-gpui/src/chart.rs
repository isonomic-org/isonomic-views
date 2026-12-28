// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The chart. Bars (up or across), lines, areas, scatter charts and heat maps draw on a
//! canvas from the library's plot parts (see `plot.rs`), with the values under the pointer
//! and at the point the keyboard walks to (see `chart_hover.rs`); pies, donuts and radar
//! charts draw with the library's charts; radial and funnel charts are in `chart_kinds.rs`.
//! A legend under the chart names the series, or a pie's slices; a press on an entry hides
//! or shows it. Records the chart cannot draw are left out with one warning, a chart of
//! more records than it can show apart is downsampled, and a chart with nothing to draw
//! says so. Every chart is named and summed up for assistive technology, which also gets
//! its records, one row each.

use ui::{
    Animation, AnimationExt, AnyElement, Context, FontWeight, Hsla, InteractiveElement,
    IntoElement, ParentElement, Role, StatefulInteractiveElement, Styled, TestSupportExt, Window,
    accesskit, component::v_flex, div, px,
};
use views_ir::NodeId;
use views_runtime::{
    ChartData, FORMATS, Frame, MAX_SPOKES, Tidied, Value, chart_point, chart_summary,
    format_or_text_in, num_text, offered_colors,
};

use crate::{
    ViewPane, chart_kinds,
    plot::{Mark, plot},
    style,
};

impl ViewPane {
    pub(crate) fn chart(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        // The host's cap on what a chart reads; what lies past it is counted, not read.
        let cap = self.rt.limits().max_chart_records;
        let list = self.rt.eval(id, "data", frame);
        let list = list.as_list().unwrap_or(&[]);
        let unread = list.len().saturating_sub(cap);
        let rows: Vec<Value> = list.iter().take(cap).cloned().collect();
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
        // The pane's own locale: a pie's labels may be written while it paints.
        let loc = self.rt.locale();
        if x_format.is_some() && kind != "scatter" {
            data.labels = (rows.iter())
                .map(|r| format_or_text_in(&r.field(&x), x_format.as_deref(), &loc))
                .collect();
        }
        let tidied = views_runtime::tidy(&mut data, &rows, &kind);
        let problem = data_problem(&tidied, unread, cap).map(|m| (m, DATA_HINT.to_string()));
        self.rt.checked_found(id, "data", frame, problem);
        let scatter = kind == "scatter";
        if scatter {
            views_runtime::order_by_x(&mut data);
        }
        let stacked = self.flag(id, "stacked", frame) && matches!(kind.as_str(), "bar" | "area");
        let horizontal = self.flag(id, "horizontal", frame) && kind == "bar";
        // Every record given, and what is drawn of them: a long line thinned to its shape, a
        // long list of categories cut to its first. Records left out or folded count too.
        let records = data.labels.len();
        let all = list.len();
        let full = (records > MAX_SPOKES).then(|| data.clone());
        let sampled = views_runtime::downsample(&mut data, &kind, stacked);
        let cut = views_runtime::cut(&mut data, &kind);
        let shown = data.labels.len();
        let one = matches!(kind.as_str(), "radial" | "funnel");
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
        let heat = kind == "heatmap";
        let h = match self.s(id, "height", frame) {
            Some(word) => views_catalog::size_px(&word),
            None if spark => style::sparkline_height().as_f32(),
            None => views_catalog::size_px("md"),
        };
        // A pie's and a radial chart's legend names its records; any other its series.
        let round = matches!(kind.as_str(), "pie" | "donut");
        let by_record = round || kind == "radial";
        let legend = if spark || heat || one && !round && kind != "radial" {
            false
        } else if self.rt.has(id, "legend") {
            self.flag(id, "legend", frame)
        } else {
            several && !by_record
        };

        let key = self.key(id, frame);
        let hidden = (self.charts.get(&key))
            .map(|c| c.hidden.clone())
            .unwrap_or_default();
        let keys: Vec<(Hsla, String)> = if by_record {
            (data.labels.iter().cloned().enumerate())
                .map(|(i, l)| (slice_color(&theme, &listed, i), l))
                .collect()
        } else {
            (colors.iter().copied())
                .zip(data.series.iter().map(|s| s.label.clone()))
                .collect()
        };
        // Empty when nothing read has a number, not only what is drawn: the first categories
        // kept can all be gaps.
        let empty = views_runtime::chart_is_empty(full.as_ref().unwrap_or(&data), &kind);
        let mut note = format!("{shown} points");
        if shown < all {
            note.push_str(&format!(" of {all}"));
        }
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
        // What assistive technology reads: the whole chart, every record read and hidden
        // series and all; the table has the records drawn, and says how many are not.
        let (fmt, xfmt) = (format.as_deref(), x_format.as_deref());
        let whole = full.as_ref().unwrap_or(&data);
        let summary = if views_runtime::chart_is_empty(whole, &kind) {
            crate::reader::word("chart.empty").to_string()
        } else {
            chart_summary(whole, &kind, horizontal, shown, fmt, xfmt, &loc)
        };
        let mut table: Vec<String> = (0..data.labels.len())
            .map(|i| chart_point(&data, i, scatter, fmt, xfmt, &loc))
            .collect();
        // A pie's "Other" slice draws the records folded into it.
        let drawn = shown + tidied.folded.saturating_sub(1);
        if drawn < all && !table.is_empty() {
            table.push(format!(
                "{} of the {all} records are not drawn",
                all - drawn
            ));
        }
        // Under a chart that draws only some of its categories, or folds a pie's tail, a
        // line that says so.
        let pie = matches!(kind.as_str(), "pie" | "donut");
        // They are the first records only when none before them was left out.
        let cut_text = if (cut > 0 || unread > 0 && sampled == 0 && !pie) && !empty {
            Some(format!(
                "Showing {}{} of {}.",
                if tidied.skipped == 0 {
                    "the first "
                } else {
                    ""
                },
                loc.number(shown as f64, 0),
                loc.number(all as f64, 0)
            ))
        } else if tidied.folded > 0 && !empty {
            Some(format!(
                "The last {} slices are folded into \"{}\".",
                loc.number(tidied.folded as f64, 0),
                views_runtime::OTHER
            ))
        } else {
            None
        };
        let legend = legend && !empty;
        // What the reader hid in the legend is not drawn, and the axis fits what is left.
        let slice_colors: Vec<Hsla> = (0..data.labels.len())
            .map(|i| slice_color(&theme, &listed, i))
            .collect();
        let (data, colors, slice_colors) =
            shown_only(data, colors, slice_colors, &hidden, by_record);
        let all_hidden = !empty
            && legend
            && hidden.len() >= keys.len()
            && (0..keys.len()).all(|i| hidden.contains(&i));

        let mark = match kind.as_str() {
            "line" => Mark::Lines,
            "area" => Mark::Areas,
            "scatter" => Mark::Dots,
            "heatmap" => Mark::Cells,
            _ => Mark::Bars,
        };
        let fmt = format.clone();
        let value_text = move |v: f64| num_text(v, fmt.as_deref(), &loc);
        let kit_id = self.eid_as("kit", id, frame);
        let fade = |el: AnyElement, this: &Self| {
            if cx.reduce_motion() {
                return el;
            }
            let time = style::enter_time(cx);
            div()
                .size_full()
                .child(el)
                .with_animation(
                    this.eid_as("in", id, frame),
                    Animation::new(time),
                    |e, d| e.opacity(d),
                )
                .into_any_element()
        };
        // A chart with no data shows the empty state; a sparkline or an xs chart is too
        // small for one and says so in a line.
        let chart = if empty && !spark && h >= views_catalog::size_px("sm") {
            let icon = match kind.as_str() {
                "line" | "area" | "scatter" => "chart-line",
                "pie" | "donut" | "radial" => "chart-pie",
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
            chart_kinds::pie(kit_id, &data, slice_colors, h, kind == "donut", value_text)
        } else if kind == "radar" {
            chart_kinds::radar(kit_id, &data, &colors, h, value_text)
        } else if kind == "radial" {
            let radial = chart_kinds::radial(&data, slice_colors, &theme, value_text);
            fade(radial, self)
        } else if kind == "funnel" {
            let color = colors.first().copied().unwrap_or(theme.chart[0]);
            fade(chart_kinds::funnel(&data, color, &theme, value_text), self)
        } else {
            let points: Vec<String> = (0..data.labels.len())
                .map(|i| {
                    chart_point(
                        &data,
                        i,
                        scatter,
                        format.as_deref(),
                        x_format.as_deref(),
                        &loc,
                    )
                })
                .collect();
            let mut plot = plot(data, colors, mark, stacked, &theme);
            plot.horizontal = horizontal;
            plot.format = format;
            plot.x_format = x_format;
            plot.locale = loc;
            plot.x_title = self.s(id, "xTitle", frame).map(Into::into);
            plot.y_title = self.s(id, "yTitle", frame).map(Into::into);
            let scale = heat.then(|| {
                let (lo, hi) = (plot.y_ticks[0], plot.y_ticks[1]);
                let base = plot.color(0);
                let title = plot.y_title.clone();
                chart_kinds::heat_scale(title, value_text(lo), value_text(hi), base, &theme)
            });
            let canvas = self.hovered_plot(id, frame, plot, points, window, cx);
            match scale {
                Some(s) => v_flex()
                    .size_full()
                    .gap_1()
                    .child(div().flex_1().min_h_0().child(canvas))
                    .child(s)
                    .into_any_element(),
                None => canvas,
            }
        };

        let label = self.s(id, "label", frame);
        let name = label
            .clone()
            .unwrap_or_else(|| views_runtime::chart_kind_name(&kind, horizontal).into());
        let mut e = v_flex()
            .id(self.eid_as("chart", id, frame))
            .test_support()
            .w_full()
            .gap_2()
            .role(Role::Figure)
            .aria_label(name.clone())
            .aria_description(summary);
        if let Some(l) = label {
            e = e.child(div().text_sm().font_weight(FontWeight::MEDIUM).child(l));
        }
        e = e.child(div().w_full().h(px(h)).child(chart));
        if let Some(text) = cut_text {
            e = e.child(self.cut_line(id, frame, text, cx));
        }
        if legend && !keys.is_empty() {
            e = e.child(self.legend(id, frame, keys, &hidden, cx));
        }
        if !table.is_empty() {
            let label = if shown < all {
                format!("{name}: data, {shown} of {all} records")
            } else {
                format!("{name}: data")
            };
            e = e.child(self.chart_table(id, frame, label, table));
        }
        e.into_any_element()
    }

    /// The chart's records for assistive technology: a table of a row per record, each
    /// read as its label and values, drawn as nothing.
    fn chart_table(
        &self,
        id: NodeId,
        frame: &Frame,
        label: String,
        rows: Vec<String>,
    ) -> AnyElement {
        div()
            .id(self.eid_as("data", id, frame))
            .test_support()
            .absolute()
            .size_0()
            .overflow_hidden()
            .role(Role::Table)
            .aria_label(label)
            .aria_row_count(rows.len())
            .a11y_synthetic_children(move |b| {
                for (i, text) in rows.into_iter().enumerate() {
                    let mut row = accesskit::Node::new(Role::Row);
                    row.set_label(text);
                    row.set_row_index(i);
                    let node = b.synthetic_node_id(i);
                    b.push_child(node, row);
                }
            })
            .into_any_element()
    }
}

/// The hint of the warning on records a chart cannot draw.
const DATA_HINT: &str = "give each record a number in the y field (and in x, for a scatter \
                         chart); a pie, radar, radial or funnel chart takes no value below zero";

/// The chart's `bad-value` warning: what tidying its records found, and the records past
/// the host's `cap` it did not read.
fn data_problem(tidied: &Tidied, unread: usize, cap: usize) -> Option<String> {
    let past = (unread > 0).then(|| {
        let s = if unread == 1 { "" } else { "s" };
        format!(
            "{} record{s} past the first {} not read",
            views_expr::grouped(unread as f64, 0),
            views_expr::grouped(cap as f64, 0)
        )
    });
    match (tidied.problem(), past) {
        (Some(a), Some(b)) => Some(format!("{a}; {b}")),
        (a, b) => a.or(b),
    }
}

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

/// The color of a pie's slice `i`: the chart's `colors` in turn, else the series colors.
fn slice_color(t: &style::Tokens, listed: &[&str], i: usize) -> Hsla {
    match listed {
        [] => style::series(t, i),
        l => style::palette(t, l[i % l.len()]),
    }
}
