// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A chart of more records than it can show apart: a line, area or bar chart keeps the
//! records that keep its shape, a scatter chart one dot per small cell of its plot. Both
//! pick the same records for the same data, so a chart does not flicker as it redraws.

use crate::{ChartData, extent};

/// The most records a chart reads from its `data`; the rest are not drawn.
pub const MAX_CHART_RECORDS: usize = 20_000;

/// The most records a line, area, bar or heat map chart draws; past it, it is downsampled.
pub const MAX_POINTS: usize = 500;

/// The most dots a scatter chart draws; past it, one dot per cell of a grid is kept.
pub const MAX_DOTS: usize = 2_000;

/// Thin `data` to what a chart of `kind` draws apart, and return how many records were
/// dropped. A line, area, bar or heat map chart of more than [`MAX_POINTS`] records keeps
/// the first and the last and, of each run between, the record whose total makes the largest
/// triangle with its neighbours' (largest-triangle-three-buckets), so peaks and dips stay; a
/// run with a gap keeps its first gap too. A scatter chart of more than [`MAX_DOTS`] keeps the
/// first dot in each cell of a grid over its extent.
pub fn downsample(data: &mut ChartData, kind: &str) -> usize {
    let n = data.labels.len();
    let keep = match kind {
        "line" | "area" | "bar" | "heatmap" if n > MAX_POINTS => {
            largest_triangles(data, MAX_POINTS)
        }
        "scatter" if n > MAX_DOTS => cells(data, MAX_DOTS),
        _ => return 0,
    };
    let kept = keep.iter().filter(|k| **k).count();
    crate::chart_tidy::retain(data, &keep);
    n - kept
}

/// Each record's total across the series, `None` where every series has a gap.
fn totals(data: &ChartData) -> Vec<Option<f64>> {
    (0..data.labels.len())
        .map(|i| {
            let mut vals = (data.series.iter()).filter_map(|s| s.values.get(i).copied().flatten());
            let first = vals.next()?;
            Some(vals.fold(first, |a, b| a + b))
        })
        .collect()
}

/// Which records to keep, about `budget` of them, by largest-triangle-three-buckets over the
/// records' totals.
fn largest_triangles(data: &ChartData, budget: usize) -> Vec<bool> {
    let ys = totals(data);
    let n = ys.len();
    let mut keep = vec![false; n];
    if n == 0 {
        return keep;
    }
    keep[0] = true;
    keep[n - 1] = true;
    // A run per kept point between the first and the last; a gap's record is kept beside it.
    let runs = budget.saturating_sub(2).max(1);
    let width = (n - 2) as f64 / runs as f64;
    let mut prev = (0.0, ys[0].unwrap_or(0.0));
    for r in 0..runs {
        let lo = 1 + (r as f64 * width) as usize;
        let hi = (1 + ((r + 1) as f64 * width) as usize).min(n - 1);
        if lo >= hi {
            continue;
        }
        // The next run's average, the third corner of each triangle.
        let (nlo, nhi) = (hi, (1 + ((r + 2) as f64 * width) as usize).min(n));
        let next = average(&ys, nlo, nhi.max(nlo + 1).min(n)).unwrap_or((n as f64 - 1.0, prev.1));
        let mut best: Option<(f64, usize)> = None;
        for (i, y) in ys.iter().enumerate().take(hi).skip(lo) {
            match y {
                None => {
                    if !(lo..i).any(|j| ys[j].is_none()) {
                        keep[i] = true;
                    }
                }
                Some(y) => {
                    let area = ((prev.0 - next.0) * (y - prev.1)
                        - (prev.0 - i as f64) * (next.1 - prev.1))
                        .abs();
                    if best.is_none_or(|b| area > b.0) {
                        best = Some((area, i));
                    }
                }
            }
        }
        if let Some((_, i)) = best {
            keep[i] = true;
            prev = (i as f64, ys[i].unwrap_or(0.0));
        }
    }
    keep
}

/// The average place and total of the records `lo..hi` that have one.
fn average(ys: &[Option<f64>], lo: usize, hi: usize) -> Option<(f64, f64)> {
    let (mut x, mut y, mut k) = (0.0, 0.0, 0.0);
    for (i, v) in ys.iter().enumerate().take(hi).skip(lo) {
        if let Some(v) = v {
            x += i as f64;
            y += v;
            k += 1.0;
        }
    }
    (k > 0.0).then(|| (x / k, y / k))
}

/// Which dots to keep: the first in each cell of a square grid of about `budget` cells over
/// the dots' extent, for every series.
fn cells(data: &ChartData, budget: usize) -> Vec<bool> {
    let side = (budget as f64).sqrt().floor().max(1.0);
    let xs = extent(data.xs.iter().flatten().copied()).unwrap_or((0.0, 0.0));
    let ys = extent((data.series.iter()).flat_map(|s| s.values.iter().flatten().copied()))
        .unwrap_or((0.0, 0.0));
    let cell = |v: f64, (lo, hi): (f64, f64)| {
        let at = (v / 2.0 - lo / 2.0) / (hi / 2.0 - lo / 2.0);
        let at = if at.is_finite() { at } else { 0.0 };
        (at * (side - 1.0)).round() as i64
    };
    let mut seen = std::collections::HashSet::new();
    (0..data.labels.len())
        .map(|i| {
            let Some(x) = data.xs.get(i).copied().flatten() else {
                return false;
            };
            let mut new = false;
            for (s, series) in data.series.iter().enumerate() {
                if let Some(y) = series.values.get(i).copied().flatten() {
                    new |= seen.insert((s, cell(x, xs), cell(y, ys)));
                }
            }
            new
        })
        .collect()
}
