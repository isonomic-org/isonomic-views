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
            parts.push(format!(
                "{} slice{s} below zero drawn as nothing",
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

/// Leave out of `data` what a chart of `kind` cannot draw, and say what was left out.
/// `rows` are the records `data` was read from, to tell a field no record has from one
/// whose values are no numbers. A record stays while any series has a number there (and,
/// for a scatter chart, its `x` is a number). A pie keeps its first series; a slice below
/// zero is drawn as nothing, and past [`MAX_SLICES`] the rest fold into one "Other" slice
/// holding their sum.
pub fn tidy(data: &mut ChartData, rows: &[Value], kind: &str) -> Tidied {
    let mut t = Tidied {
        missing: (data.series.iter())
            .filter(|s| !rows.is_empty() && !rows.iter().any(|r| has(r, &s.key)))
            .map(|s| s.key.clone())
            .collect(),
        ..Tidied::default()
    };
    let n = data.labels.len();
    let scatter = kind == "scatter";
    let keep: Vec<bool> = (0..n)
        .map(|i| {
            let any = data
                .series
                .iter()
                .any(|s| s.values.get(i).copied().flatten().is_some());
            any && (!scatter || data.xs.get(i).copied().flatten().is_some())
        })
        .collect();
    t.skipped = keep.iter().filter(|k| !**k).count();
    // The missing fields' records are reported by name, not once more as a count.
    if !data.series.is_empty() && data.series.iter().all(|s| t.missing.contains(&s.key)) {
        t.skipped = 0;
    }
    retain(data, &keep);
    if matches!(kind, "pie" | "donut") {
        data.series.truncate(1);
        if let Some(s) = data.series.first_mut() {
            for v in s.values.iter_mut().flatten() {
                if *v < 0.0 {
                    t.below_zero += 1;
                    *v = 0.0;
                }
            }
        }
        t.folded = fold(data);
    }
    t
}

fn has(row: &Value, key: &str) -> bool {
    matches!(row, Value::Map(m) if m.contains_key(key))
}

/// Keep record `i` of every list in `data` where `keep[i]`.
fn retain(data: &mut ChartData, keep: &[bool]) {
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

/// Whether there is nothing to draw: no record, or a pie whose slices add up to nothing.
pub fn chart_is_empty(data: &ChartData, kind: &str) -> bool {
    if data.labels.is_empty() || data.series.is_empty() {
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
