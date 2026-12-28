// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The chart kinds that draw without the canvas axes: a pie or a donut and a radar chart
//! with the library's charts (which show the value under the pointer and draw in from the
//! theme's motion), a radial chart of a ring per record, a funnel of centred bars, and the
//! scale under a heat map. Each value they draw is also said in words: on the chart, or in
//! the data the chart gives assistive technology.

use std::f32::consts::PI;

use ui::{
    AnyElement, Bounds, ElementId, Hsla, IntoElement, ParentElement, Pixels, SharedString, Styled,
    TextAlign, canvas,
    component::{
        chart::{PieChart, RadarChart},
        h_flex,
        plot::{
            PlotLabel,
            label::{TEXT_GAP, TEXT_HEIGHT, Text},
            shape::{Arc, ArcData},
        },
        v_flex,
    },
    div, point, px, relative,
};
use views_runtime::{ChartData, NO_VALUE};

use crate::{plot::AREA_FILL, style};

/// A pie's radius, as a share of the chart's height.
const PIE_RADIUS: f32 = 0.42;
/// A donut's hole, as a share of its radius.
const DONUT_HOLE: f32 = 0.6;
/// How much of a radial chart's radius its rings take; the hole is the rest.
const RINGS: f32 = 0.75;
/// The share of a ring's band its arc fills.
const RING_BAND: f32 = 0.7;
/// How far round a full radial ring reaches: three quarters of a turn.
const RING_TURN: f32 = PI * 1.5;

/// A pie or a donut of the first series.
pub(crate) fn pie(
    id: ElementId,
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
        .id(id)
        .value(|p| p.1 as f32)
        .color(move |p| colors.get(p.0).copied().unwrap_or_default())
        .tooltip_value(move |_, v, _| SharedString::from(text(v as f64)))
        .outer_radius(h * PIE_RADIUS);
    if donut {
        c = c.inner_radius_ratio(DONUT_HOLE);
    }
    c.into_any_element()
}

/// A radar chart: a spoke per record, and a closed outline per series through its values.
/// A gap is the centre. Two records make two spokes facing each other.
pub(crate) fn radar(
    id: ElementId,
    data: &ChartData,
    colors: &[Hsla],
    h: f32,
    text: impl Fn(f64) -> String + 'static,
) -> AnyElement {
    let labels: Vec<SharedString> = data.labels.iter().cloned().map(Into::into).collect();
    let mut c = RadarChart::new(0..labels.len())
        .id(id)
        .label(move |i| labels.get(*i).cloned().unwrap_or_default())
        .tooltip_value(move |_, _, v| SharedString::from(text(v)))
        .outer_radius(h * PIE_RADIUS)
        .dot();
    for (s, color) in data.series.iter().zip(colors) {
        let values = s.values.clone();
        c = c
            .value(move |i| values.get(*i).copied().flatten().unwrap_or(0.0))
            .stroke(*color)
            .fill(color.opacity(AREA_FILL));
    }
    c.into_any_element()
}

/// A radial chart of the first series: a ring per record from the outside in, each an arc
/// as far round as its value is of the largest, over a faint track, with the record's
/// label and value at its start. A gap (or a ring hidden in the legend) is the track alone,
/// read as no value.
pub(crate) fn radial(
    data: &ChartData,
    colors: Vec<Hsla>,
    t: &style::Tokens,
    text: impl Fn(f64) -> String + 'static,
) -> AnyElement {
    let values: Vec<Option<f64>> = (data.series.first())
        .map(|s| s.values.clone())
        .unwrap_or_default();
    let words = ring_words(&data.labels, &values, &text);
    let top = values.iter().flatten().copied().fold(0.0, f64::max);
    let (track, ink) = (t.chart_grid, t.muted_foreground);
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, _, window, cx| {
            let n = values.len().max(1) as f32;
            let r = bounds.size.width.min(bounds.size.height).as_f32() / 2.;
            let band = r * RINGS / n;
            let (mid_x, mid_y) = (
                bounds.size.width.as_f32() / 2.,
                bounds.size.height.as_f32() / 2.,
            );
            let mut labels = Vec::new();
            // Rings thinner than a line of text label every few.
            let k = (TEXT_HEIGHT / band).ceil().max(1.) as usize;
            for (i, v) in values.iter().enumerate() {
                let outer = r - i as f32 * band;
                let ring = Arc::new()
                    .inner_radius(outer - band * RING_BAND)
                    .outer_radius(outer);
                let full = ArcData::new(&(), i, 1., 0., RING_TURN);
                ring.paint(&full, track, &bounds, window);
                if let Some(v) = v {
                    let share = if top > 0.0 { (v / top) as f32 } else { 0. };
                    let arc = ArcData::new(&(), i, share, 0., RING_TURN * share);
                    let color = colors.get(i).copied().unwrap_or_default();
                    ring.paint(&arc, color, &bounds, window);
                }
                if i % k == 0 {
                    // Left of where the ring starts, at twelve o'clock.
                    let y = mid_y - (outer - band * RING_BAND / 2.) - TEXT_HEIGHT / 2.;
                    let at = point(px(mid_x - TEXT_GAP * 2.), px(y));
                    labels.push(Text::new(words[i].clone(), at, ink).align(TextAlign::Right));
                }
            }
            PlotLabel::new(labels).paint(&bounds, window, cx);
        },
    )
    .size_full()
    .into_any_element()
}

/// A funnel of the first series: a centred bar per record, as wide as its value is of the
/// largest, with its label, and its value and share of the first record beside it. A gap
/// has no bar and reads as no value; with no first value there are no shares.
pub(crate) fn funnel(
    data: &ChartData,
    color: Hsla,
    t: &style::Tokens,
    text: impl Fn(f64) -> String,
) -> AnyElement {
    let values: Vec<Option<f64>> = data
        .series
        .first()
        .map(|s| s.values.clone())
        .unwrap_or_default();
    let top = values.iter().flatten().copied().fold(0.0, f64::max);
    let words = stage_words(&values, &text);
    let rows = (data.labels.iter().zip(&values).zip(words)).map(|((label, v), of_first)| {
        let share = match v {
            Some(v) if top > 0.0 => (v / top) as f32,
            _ => 0.,
        };
        h_flex()
            .flex_1()
            .min_h_0()
            .gap_2()
            .items_center()
            .text_xs()
            .child(
                div()
                    .w(style::size(24))
                    .truncate()
                    .text_color(t.muted_foreground)
                    .child(label.clone()),
            )
            .child(
                h_flex().flex_1().h_full().justify_center().child(
                    div()
                        .h_full()
                        .w(relative(share))
                        .rounded(t.radius)
                        .bg(color),
                ),
            )
            .child(div().w(style::size(24)).child(of_first))
    });
    v_flex()
        .size_full()
        .gap_1()
        .children(rows)
        .into_any_element()
}

/// What a funnel says beside each stage: its value and its share of the first stage's, or
/// [`NO_VALUE`] for a gap; no share when the first stage has no value above zero.
fn stage_words(values: &[Option<f64>], text: &impl Fn(f64) -> String) -> Vec<String> {
    let first = values.first().copied().flatten().unwrap_or(0.0);
    (values.iter())
        .map(|v| match v {
            Some(v) if first > 0.0 => format!("{} ({:.0}%)", text(*v), v / first * 100.0),
            _ => value_or_gap(*v, text),
        })
        .collect()
}

/// What a radial chart says at each ring's start: its label and value, or [`NO_VALUE`].
fn ring_words(
    labels: &[String],
    values: &[Option<f64>],
    text: &impl Fn(f64) -> String,
) -> Vec<SharedString> {
    (labels.iter().zip(values))
        .map(|(l, v)| format!("{l} {}", value_or_gap(*v, text)).into())
        .collect()
}

/// A value in words, or [`NO_VALUE`] for a gap.
fn value_or_gap(v: Option<f64>, text: &impl Fn(f64) -> String) -> String {
    v.map_or_else(|| NO_VALUE.to_string(), text)
}

/// The scale under a heat map: the value axis's title when it has one, its lowest value, a
/// swatch per step of its palette, and its highest value.
pub(crate) fn heat_scale(
    title: Option<SharedString>,
    lo: String,
    hi: String,
    base: Hsla,
    t: &style::Tokens,
) -> AnyElement {
    let steps = style::HEAT_STEPS;
    let swatches = (1..=steps).map(|k| {
        let c = style::sequential(t.background, base, k as f32 / steps as f32);
        div().size(style::step(3)).bg(c)
    });
    h_flex()
        .gap_1()
        .items_center()
        .text_xs()
        .text_color(t.muted_foreground)
        .children(title)
        .child(lo)
        .children(swatches)
        .child(hi)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(v: f64) -> String {
        v.to_string()
    }

    #[test]
    fn a_funnel_shares_the_first_stage_and_reads_gaps() {
        let words = stage_words(&[Some(200.0), None, Some(50.0)], &text);
        assert_eq!(words, ["200 (100%)", NO_VALUE, "50 (25%)"]);
        // With no first value, no stage has a share; not the first value found later.
        let words = stage_words(&[None, Some(300.0), Some(150.0)], &text);
        assert_eq!(words, [NO_VALUE, "300", "150"]);
    }

    /// Through the records as the chart reads them: a funnel whose first stage is null
    /// keeps that stage, reads it as no value, and gives no stage a share.
    #[test]
    fn a_null_first_stage_reaches_the_funnel() {
        use views_runtime::Value;
        let row = |k: &str, v: Value| {
            Value::map(
                [("k".to_string(), Value::str(k)), ("v".to_string(), v)]
                    .into_iter()
                    .collect(),
            )
        };
        let rows = vec![
            row("a", Value::Null),
            row("b", Value::Num(300.0)),
            row("c", Value::Num(150.0)),
        ];
        for kind in ["funnel", "radial"] {
            let mut data = views_runtime::chart_data(&rows, "k", &Value::str("v"));
            views_runtime::tidy(&mut data, &rows, kind);
            let words = stage_words(&data.series[0].values, &text);
            assert_eq!(words, [NO_VALUE, "300", "150"], "{kind}");
            let rings = ring_words(&data.labels, &data.series[0].values, &text);
            assert_eq!(rings[0].as_ref(), "a no value", "{kind}");
        }
    }

    #[test]
    fn a_gap_reads_as_no_value() {
        assert_eq!(value_or_gap(None, &text), NO_VALUE);
        assert_eq!(value_or_gap(Some(0.0), &text), "0");
    }
}
