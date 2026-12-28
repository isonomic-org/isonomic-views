// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A chart's records at their edges: the records a chart cannot draw are left out and
//! counted, so the renderer reports them once per chart; a pie's slices below zero are drawn
//! as nothing; a pie of many slices folds its tail into one; and the point under the pointer.

use views_expr::Value;

use crate::ChartData;

/// The most slices a pie draws on their own; the rest fold into one slice, "Other".
pub const MAX_SLICES: usize = 12;

/// The label of the slice a pie's tail folds into.
pub const OTHER: &str = "Other";

/// What tidying a chart's records found.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Tidied {
    /// Records left out: no series has a number there (or, in a scatter chart, `x` is none).
    pub skipped: usize,
    /// Pie slices below zero, drawn as nothing.
    pub below_zero: usize,
    /// Pie slices folded into "Other".
    pub folded: usize,
    /// The series fields no record has.
    pub missing: Vec<String>,
    /// Whether the values below zero were a pie's slices, for the warning's words.
    pub slices: bool,
}

impl Tidied {
    /// One sentence for the chart's warning, or None when nothing is wrong. Folding a long
    /// pie is the documented look, not a problem.
    pub fn problem(&self) -> Option<String> {
        let mut parts = Vec::new();
        if !self.missing.is_empty() {
            let names: Vec<String> = self.missing.iter().map(|m| format!("'{m}'")).collect();
            parts.push(format!("no record has the field {}", names.join(", ")));
        }
        if self.skipped > 0 {
            let s = if self.skipped == 1 { "" } else { "s" };
            parts.push(format!(
                "{} record{s} without a number left out",
                self.skipped
            ));
        }
        if self.below_zero > 0 {
            let s = if self.below_zero == 1 { "" } else { "s" };
            let what = if self.slices { "slice" } else { "value" };
            parts.push(format!(
                "{} {what}{s} below zero drawn as nothing",
                self.below_zero
            ));
        }
        (!parts.is_empty()).then(|| parts.join("; "))
    }
}

/// The `size` field of each record as a number, for a scatter chart's dots.
pub fn sizes_of(rows: &[Value], field: &str) -> Vec<Option<f64>> {
    rows.iter()
        .map(|r| match r.field(field) {
            Value::Num(n) if n.is_finite() => Some(n),
            Value::Str(s) => s.trim().parse().ok().filter(|n: &f64| n.is_finite()),
            _ => None,
        })
        .collect()
}

/// The kinds of chart that draw a record whose values are all null or missing as a gap in
/// its place: an empty band, a break in a line or an area, an empty cell, a ring's track
/// alone, a funnel stage with no bar; each reads as no value.
pub const GAPPED: &[&str] = &[
    "bar",
    "line",
    "area",
    "heatmap",
    "sparkline",
    "radial",
    "funnel",
];

/// The kinds that measure from zero outward and draw a value below zero as nothing.
const FROM_ZERO: &[&str] = &["pie", "donut", "radar", "radial", "funnel"];

/// Leave out of `data` what a chart of `kind` cannot draw, and say what was left out.
/// `rows` are the records `data` was read from, to tell a field no record has from one
/// whose values are no numbers. A record stays while any series has a number there (and,
/// for a scatter chart, its `x` is a number); in a chart that draws gaps ([`GAPPED`]), a
/// record whose values are all null or missing stays too, as a gap. A pie, a radial and a
/// funnel chart keep their first series (before any record is left out); a pie past [`MAX_SLICES`] the rest fold into one "Other" slice holding their sum; a
/// pie, a radar, a radial or a funnel chart draws a value below zero as nothing.
pub fn tidy(data: &mut ChartData, rows: &[Value], kind: &str) -> Tidied {
    let mut t = Tidied {
        missing: (data.series.iter())
            .filter(|s| !rows.is_empty() && !rows.iter().any(|r| has(r, &s.key)))
            .map(|s| s.key.clone())
            .collect(),
        ..Tidied::default()
    };
    // A chart of one series reads only its first, before records are kept or left out,
    // so a record only another series has a number for is not drawn as nothing.
    let round = matches!(kind, "pie" | "donut");
    if round || matches!(kind, "radial" | "funnel") {
        data.series.truncate(1);
    }
    let n = data.labels.len();
    let scatter = kind == "scatter";
    let gapped = GAPPED.contains(&kind);
    let keep: Vec<bool> = (0..n)
        .map(|i| {
            let any = data
                .series
                .iter()
                .any(|s| s.values.get(i).copied().flatten().is_some());
            let blank = || {
                let row = rows.get(i).unwrap_or(&Value::Null);
                (data.series.iter()).all(|s| row.field(&s.key).is_null())
            };
            (any || (gapped && blank()))
                && (!scatter || data.xs.get(i).copied().flatten().is_some())
        })
        .collect();
    t.skipped = keep.iter().filter(|k| !**k).count();
    // The missing fields' records are reported by name, not once more as a count.
    if !data.series.is_empty() && data.series.iter().all(|s| t.missing.contains(&s.key)) {
        t.skipped = 0;
    }
    retain(data, &keep);
    if FROM_ZERO.contains(&kind) {
        t.slices = round;
        for v in data.series.iter_mut().flat_map(|s| s.values.iter_mut()) {
            if let Some(x) = v
                && *x < 0.0
            {
                t.below_zero += 1;
                *x = 0.0;
            }
        }
    }
    if round {
        t.folded = fold(data);
    }
    t
}

fn has(row: &Value, key: &str) -> bool {
    matches!(row, Value::Map(m) if m.contains_key(key))
}

/// Put a scatter chart's records in order of their `x`, low to high (a record without one
/// last), so the keyboard walks its dots from left to right. Records of the same `x` keep
/// their order.
pub fn order_by_x(data: &mut ChartData) {
    let mut order: Vec<usize> = (0..data.labels.len()).collect();
    let x = |i: usize| data.xs.get(i).copied().flatten();
    order.sort_by(|a, b| match (x(*a), x(*b)) {
        (Some(p), Some(q)) => p.total_cmp(&q),
        (p, q) => p.is_none().cmp(&q.is_none()),
    });
    fn pick<T: Clone>(v: &mut Vec<T>, order: &[usize]) {
        if v.len() == order.len() {
            *v = order.iter().map(|i| v[*i].clone()).collect();
        }
    }
    pick(&mut data.labels, &order);
    pick(&mut data.xs, &order);
    pick(&mut data.sizes, &order);
    for s in &mut data.series {
        pick(&mut s.values, &order);
    }
}

/// Keep record `i` of every list in `data` where `keep[i]`.
pub(crate) fn retain(data: &mut ChartData, keep: &[bool]) {
    fn sift<T>(v: &mut Vec<T>, keep: &[bool]) {
        let mut i = 0;
        v.retain(|_| {
            i += 1;
            keep.get(i - 1).copied().unwrap_or(true)
        });
    }
    sift(&mut data.labels, keep);
    sift(&mut data.xs, keep);
    sift(&mut data.sizes, keep);
    for s in &mut data.series {
        sift(&mut s.values, keep);
    }
}

/// Fold a pie's slices past [`MAX_SLICES`] into one "Other" slice; the number folded.
fn fold(data: &mut ChartData) -> usize {
    let n = data.labels.len();
    if n <= MAX_SLICES + 1 {
        return 0;
    }
    let Some(s) = data.series.first_mut() else {
        return 0;
    };
    let rest: f64 = s.values.drain(MAX_SLICES..).flatten().sum();
    s.values.push(Some(rest));
    data.labels.truncate(MAX_SLICES);
    data.labels.push(OTHER.into());
    data.xs.truncate(MAX_SLICES);
    data.xs.push(None);
    data.sizes.truncate(MAX_SLICES);
    n - MAX_SLICES
}

/// Whether there is nothing to draw: no record, no number at all (only gaps), or a pie
/// whose slices add up to nothing.
pub fn chart_is_empty(data: &ChartData, kind: &str) -> bool {
    let none = || (data.series.iter()).all(|s| s.values.iter().all(Option::is_none));
    if data.labels.is_empty() || data.series.is_empty() || none() {
        return true;
    }
    matches!(kind, "pie" | "donut") && (data.series[0].values.iter().flatten()).sum::<f64>() <= 0.0
}

/// The index of the value in `xs`, sorted from low to high, nearest to `at`; a tie goes to
/// the earlier. None when `xs` is empty.
pub fn nearest(xs: &[f64], at: f64) -> Option<usize> {
    let i = xs.partition_point(|x| *x < at);
    match (i.checked_sub(1), xs.get(i)) {
        (Some(lo), Some(hi)) => Some(if at - xs[lo] <= hi - at { lo } else { i }),
        (Some(lo), None) => Some(lo),
        (None, Some(_)) => Some(i),
        (None, None) => None,
    }
}
