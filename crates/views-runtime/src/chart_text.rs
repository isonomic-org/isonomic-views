// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A chart in words, for assistive technology: one sentence that sums it up, and a line per
//! record, which is also what the keyboard reads out as it walks the points.

use views_expr::Locale;

use crate::{ChartData, extent, num_text};

/// What a gap reads as.
pub const NO_VALUE: &str = "no value";

/// The name of a chart kind, as the summary starts.
pub fn chart_kind_name(kind: &str, horizontal: bool) -> &'static str {
    match kind {
        "bar" if horizontal => "Horizontal bar chart",
        "line" => "Line chart",
        "area" => "Area chart",
        "pie" => "Pie chart",
        "donut" => "Donut chart",
        "scatter" => "Scatter chart",
        "sparkline" => "Sparkline",
        "radar" => "Radar chart",
        "radial" => "Radial chart",
        "heatmap" => "Heat map",
        "funnel" => "Funnel chart",
        _ => "Bar chart",
    }
}

/// One sentence about `data`, all the records read before any are thinned: its kind, how
/// many records (and how many of them are `shown`, when fewer) and series, and each series'
/// lowest and highest value with where they are, in `format`. A scatter chart gives its x
/// range too. Numbers are written by `loc`.
pub fn chart_summary(
    data: &ChartData,
    kind: &str,
    horizontal: bool,
    shown: usize,
    format: Option<&str>,
    x_format: Option<&str>,
    loc: &Locale,
) -> String {
    let text = |v: f64, f: Option<&str>| num_text(v, f, loc);
    let name = chart_kind_name(kind, horizontal);
    let n = data.labels.len();
    let mut out = format!("{name}, {n} {}", if n == 1 { "point" } else { "points" });
    if shown < n {
        out.push_str(&format!(", {shown} shown"));
    }
    if data.series.len() > 1 {
        out.push_str(&format!(", {} series", data.series.len()));
    }
    let mut parts = Vec::new();
    if kind == "scatter"
        && let Some((lo, hi)) = extent(data.xs.iter().flatten().copied())
    {
        parts.push(format!(
            "x from {} to {}",
            text(lo, x_format),
            text(hi, x_format)
        ));
    }
    for s in &data.series {
        let mut lo: Option<(f64, usize)> = None;
        let mut hi: Option<(f64, usize)> = None;
        for (i, v) in s.values.iter().enumerate() {
            let Some(v) = *v else { continue };
            if lo.is_none_or(|l| v < l.0) {
                lo = Some((v, i));
            }
            if hi.is_none_or(|h| v > h.0) {
                hi = Some((v, i));
            }
        }
        let (Some(lo), Some(hi)) = (lo, hi) else {
            continue;
        };
        let at = |i: usize| data.labels.get(i).cloned().unwrap_or_default();
        parts.push(format!(
            "{}: lowest {} ({}), highest {} ({})",
            s.label,
            text(lo.0, format),
            at(lo.1),
            text(hi.0, format),
            at(hi.1)
        ));
    }
    if !parts.is_empty() {
        out.push_str(". ");
        out.push_str(&parts.join("; "));
    }
    out
}

/// Record `i` in words: its label and each series' value there in `format` (a gap reads
/// [`NO_VALUE`]); with one series, just the value. A scatter chart's record reads its x, y
/// and size, or its x and [`NO_VALUE`] when no series shown has a value there. Numbers are
/// written by `loc`.
pub fn chart_point(
    data: &ChartData,
    i: usize,
    scatter: bool,
    format: Option<&str>,
    x_format: Option<&str>,
    loc: &Locale,
) -> String {
    let text = |v: Option<f64>, f: Option<&str>| match v {
        Some(v) => num_text(v, f, loc),
        None => NO_VALUE.into(),
    };
    let value = |s: &crate::Series| text(s.values.get(i).copied().flatten(), format);
    if scatter {
        let x = text(data.xs.get(i).copied().flatten(), x_format);
        let mut parts: Vec<String> = (data.series.iter())
            .filter(|s| s.values.get(i).copied().flatten().is_some())
            .map(|s| format!("{} x {x}, y {}", s.label, value(s)))
            .collect();
        if let Some(Some(z)) = data.sizes.get(i) {
            parts.push(format!("size {}", text(Some(*z), None)));
        }
        if parts.is_empty() {
            return format!("x {x}: {NO_VALUE}");
        }
        return parts.join(", ");
    }
    let label = data.labels.get(i).cloned().unwrap_or_default();
    match data.series.as_slice() {
        [one] => format!("{label}: {}", value(one)),
        all => {
            let vals: Vec<String> = all
                .iter()
                .map(|s| format!("{} {}", s.label, value(s)))
                .collect();
            format!("{label}: {}", vals.join(", "))
        }
    }
}
