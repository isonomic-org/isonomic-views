// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The numbers behind a `Chart`: the series read from its records, bars and areas stacked
//! one on another, and a value range with round ticks. The renderer only draws them.

use views_expr::Value;

/// One series: the field it reads, the name in the legend, its palette color if set, and a
/// value per record (`None` where the field is no number).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Series {
    pub key: String,
    pub label: String,
    pub color: Option<String>,
    pub values: Vec<Option<f64>>,
}

/// What a chart shows: a label per record (its `x` field as text), the `x` field as a
/// number where it is one (for a scatter chart), and the series.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ChartData {
    pub labels: Vec<String>,
    pub xs: Vec<Option<f64>>,
    pub series: Vec<Series>,
    /// A scatter chart's `size` field per record, where it is a number; empty without one.
    pub sizes: Vec<Option<f64>>,
}

/// The series `y` names: a field name, or a list of field names and records
/// `{key, label, color}`. Entries without a key are left out.
pub fn series_of(y: &Value) -> Vec<(String, String, Option<String>)> {
    let one = |v: &Value| match v {
        Value::Map(_) => {
            let key = v.field("key").to_text();
            let label = v.field("label");
            let color = v.field("color");
            Some((
                key.clone(),
                if label.is_null() {
                    key
                } else {
                    label.to_text()
                },
                (!color.is_null()).then(|| color.to_text()),
            ))
        }
        Value::Null => None,
        other => Some((other.to_text(), other.to_text(), None)),
    };
    let all: Vec<_> = match y {
        Value::List(l) => l.iter().filter_map(one).collect(),
        other => one(other).into_iter().collect(),
    };
    all.into_iter().filter(|(k, _, _)| !k.is_empty()).collect()
}

/// Read the chart's records: `x` gives each record's label, `y` its series.
pub fn chart_data(rows: &[Value], x: &str, y: &Value) -> ChartData {
    let series = series_of(y)
        .into_iter()
        .map(|(key, label, color)| Series {
            values: rows.iter().map(|r| number(&r.field(&key))).collect(),
            key,
            label,
            color,
        })
        .collect();
    ChartData {
        labels: rows.iter().map(|r| r.field(x).to_text()).collect(),
        xs: rows.iter().map(|r| number(&r.field(x))).collect(),
        series,
        sizes: vec![],
    }
}

fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Num(n) if n.is_finite() => Some(*n),
        Value::Str(s) => s.trim().parse().ok().filter(|n: &f64| n.is_finite()),
        _ => None,
    }
}

/// Where each value's bar or band starts and ends, per series and record. Unstacked, every
/// one starts at zero. Stacked, each sits on the series before it: values above zero on
/// those above zero, values below on those below. A missing value is zero high.
pub fn spans(series: &[Series], stacked: bool) -> Vec<Vec<(f64, f64)>> {
    let n = series.iter().map(|s| s.values.len()).max().unwrap_or(0);
    let (mut up, mut down) = (vec![0.0; n], vec![0.0; n]);
    series
        .iter()
        .map(|s| {
            (0..n)
                .map(|i| {
                    let v = s.values.get(i).copied().flatten().unwrap_or(0.0);
                    if !stacked {
                        return (0.0, v);
                    }
                    let at = if v < 0.0 { &mut down[i] } else { &mut up[i] };
                    let base = *at;
                    *at += v;
                    (base, *at)
                })
                .collect()
        })
        .collect()
}

/// The lowest and highest value across `spans`, and zero.
pub fn span_extent(spans: &[Vec<(f64, f64)>]) -> (f64, f64) {
    spans
        .iter()
        .flatten()
        .fold((0.0, 0.0), |(lo, hi), &(a, b)| {
            (lo.min(a).min(b), hi.max(a).max(b))
        })
}

/// The lowest and highest of `values`; `None` when there is none.
pub fn extent(values: impl IntoIterator<Item = f64>) -> Option<(f64, f64)> {
    values
        .into_iter()
        .filter(|v| v.is_finite())
        .fold(None, |acc, v| match acc {
            None => Some((v, v)),
            Some((lo, hi)) => Some((lo.min(v), hi.max(v))),
        })
}

/// Where `v` sits between `lo` (0) and `hi` (1); None when that is no finite number (a flat
/// range). Halves first, so a range from the lowest to the highest number still divides.
pub fn share_of(v: f64, lo: f64, hi: f64) -> Option<f64> {
    let at = (v / 2.0 - lo / 2.0) / (hi / 2.0 - lo / 2.0);
    at.is_finite().then_some(at)
}

/// A chart's value `v` as text by the reader's locale, through `format` when it names one.
pub fn num_text(v: f64, format: Option<&str>, loc: &views_expr::Locale) -> String {
    crate::format_or_text_in(&views_expr::Value::Num(v), format, loc)
}

/// Round ticks that cover `lo` to `hi` in about `count` steps of 1, 2 or 5 times a power
/// of ten. The first tick is at or below `lo` and the last at or above `hi`; an empty or
/// flat range still gets a step.
pub fn ticks(lo: f64, hi: f64, count: usize) -> Vec<f64> {
    let (lo, hi) = match (lo.is_finite(), hi.is_finite()) {
        (true, true) if lo <= hi => (lo, hi),
        (true, true) => (hi, lo),
        _ => (0.0, 1.0),
    };
    let (lo, hi) = if hi - lo < f64::EPSILON * lo.abs().max(1.0) {
        if lo == 0.0 {
            (0.0, 1.0)
        } else {
            (lo - lo.abs() / 2.0, hi + hi.abs() / 2.0)
        }
    } else {
        (lo, hi)
    };
    // Halving a flat range at the edge of the numbers can overflow; keep both ends finite.
    let (lo, hi) = (lo.max(f64::MIN), hi.min(f64::MAX));
    // Divide first, so a range wider than the largest number still has a finite step.
    let n = count.max(1) as f64;
    let raw = hi / n - lo / n;
    // A step of `m / inv` or `m * mag`: dividing by a whole power of ten keeps 0.3 at 0.3.
    let exp = raw.log10().floor() as i32;
    let (mag, inv) = if exp < 0 {
        (1.0, 10f64.powi(-exp))
    } else {
        (10f64.powi(exp), 1.0)
    };
    let m = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .find(|m| m * mag / inv >= raw)
        .unwrap_or(10.0);
    let at = |k: f64| k * m * mag / inv;
    let step = at(1.0);
    let first = (lo / step).floor();
    let last = (hi / step).ceil();
    let n = ((last - first) as usize).min(100);
    // A round tick past the largest number is that number.
    (0..=n)
        .map(|i| at(first + i as f64).clamp(f64::MIN, f64::MAX))
        .collect()
}

/// A tick's text: no trailing zeros, at most the digits its step needs.
pub fn tick_text(v: f64, ticks: &[f64]) -> String {
    let step = match ticks {
        [a, b, ..] => (b - a).abs(),
        _ => 1.0,
    };
    let digits = if step >= 1.0 || step <= 0.0 {
        0
    } else {
        (-step.log10().floor()) as usize
    };
    let s = format!("{v:.digits$}");
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') {
        s[1..].to_string()
    } else {
        s
    }
}
