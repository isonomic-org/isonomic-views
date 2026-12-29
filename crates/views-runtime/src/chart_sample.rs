// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A chart of more records than it can show apart. A line, area or sparkline chart keeps
//! the records that keep each series' shape, a scatter chart one dot per small cell of its
//! plot; both pick the same records for the same data, so a chart does not flicker as it
//! redraws. A chart of categories (bars, a heat map's rows, a radar's spokes, a radial
//! chart's rings, a funnel's stages) is never sampled: past its cap it draws its first
//! records and says so.

use crate::{ChartData, extent, share_of};

/// The most records a line, area or sparkline chart draws; past it, it is downsampled. Also
/// the most bars, or heat map rows, a chart draws; past it, the first are drawn.
pub const MAX_POINTS: usize = 500;

/// The fewest records a downsampled chart keeps of each of its series.
pub const MIN_SERIES_POINTS: usize = 50;

/// The most dots a scatter chart draws; past it, one dot per cell of a grid is kept.
pub const MAX_DOTS: usize = 2_000;

/// The most spokes of a radar chart, or rings of a radial chart; past it, the first.
pub const MAX_SPOKES: usize = 24;

/// The most stages of a funnel; past it, the first.
pub const MAX_STAGES: usize = 50;

/// Thin `data` to what a chart of `kind` draws apart, and return how many records were
/// dropped. A line, area or sparkline chart of more than [`MAX_POINTS`] records keeps the
/// first and the last; of each series, its lowest and highest value, the first null in each
/// bucket, a null wherever one lies between two values kept, and, of each bucket, the record
/// that makes the largest triangle with its neighbours (largest-triangle-three-buckets), so
/// each series' peaks, dips and gaps stay. Each series has an even share of the budget, at least [`MIN_SERIES_POINTS`]; a
/// `stacked` chart thins by each record's total instead, the shape it draws on top. A scatter
/// chart of more than [`MAX_DOTS`] keeps the first dot in each cell of a grid over its extent.
/// Other kinds are not sampled: see [`cut`].
pub fn downsample(data: &mut ChartData, kind: &str, stacked: bool) -> usize {
    let n = data.labels.len();
    let keep = match kind {
        "line" | "area" | "sparkline" if n > MAX_POINTS => {
            let mut keep = vec![false; n];
            if stacked || data.series.len() <= 1 {
                let ys = totals(data);
                largest_triangles(&ys, MAX_POINTS, &mut keep);
                keep_breaks(&ys, &mut keep);
            } else {
                let each = (MAX_POINTS / data.series.len()).max(MIN_SERIES_POINTS);
                for s in &data.series {
                    largest_triangles(&s.values, each, &mut keep);
                }
                // After every series has picked, so no later pick splits a kept break off.
                for s in &data.series {
                    keep_breaks(&s.values, &mut keep);
                }
            }
            keep
        }
        "scatter" if n > MAX_DOTS => cells(data, MAX_DOTS),
        _ => return 0,
    };
    let kept = keep.iter().filter(|k| **k).count();
    crate::chart_tidy::retain(data, &keep);
    n - kept
}

/// The most records a chart of `kind` draws, when it draws only its first: bars and a heat
/// map's rows ([`MAX_POINTS`]), radar spokes and radial rings ([`MAX_SPOKES`]), funnel stages
/// ([`MAX_STAGES`]). None for the kinds that are sampled or fold their tail.
pub fn chart_cap(kind: &str) -> Option<usize> {
    match kind {
        "bar" | "heatmap" => Some(MAX_POINTS),
        "radar" | "radial" => Some(MAX_SPOKES),
        "funnel" => Some(MAX_STAGES),
        _ => None,
    }
}

/// Keep the first [`chart_cap`] records of a chart of `kind`, and return how many were cut.
/// Categories have no shape to sample, so the records drawn are the first, in order.
pub fn cut(data: &mut ChartData, kind: &str) -> usize {
    let n = data.labels.len();
    let Some(cap) = chart_cap(kind).filter(|c| n > *c) else {
        return 0;
    };
    let keep: Vec<bool> = (0..n).map(|i| i < cap).collect();
    crate::chart_tidy::retain(data, &keep);
    n - cap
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

/// Mark in `keep` the records of `ys` to keep, about `budget` of them: the first and the
/// last, the lowest and the highest, the first null in each bucket, and the record of each
/// bucket between by largest-triangle-three-buckets.
fn largest_triangles(ys: &[Option<f64>], budget: usize, keep: &mut [bool]) {
    let n = ys.len().min(keep.len());
    if n == 0 {
        return;
    }
    keep[0] = true;
    keep[n - 1] = true;
    let runs = budget.saturating_sub(2).max(1);
    let mut lo: Option<(f64, usize)> = None;
    let mut hi: Option<(f64, usize)> = None;
    // The bucket of the last gap kept: one gap a bucket is enough to break the line there,
    // and every bucket a run of nulls covers keeps one.
    let mut gap_in = None;
    let bucket = |i: usize| i.saturating_sub(1) * runs / n.saturating_sub(2).max(1);
    for (i, y) in ys.iter().enumerate().take(n) {
        match y {
            Some(y) => {
                if lo.is_none_or(|l| *y < l.0) {
                    lo = Some((*y, i));
                }
                if hi.is_none_or(|h| *y > h.0) {
                    hi = Some((*y, i));
                }
            }
            // A bucket's first null stays, so the line breaks where it did.
            None if gap_in != Some(bucket(i)) => {
                keep[i] = true;
                gap_in = Some(bucket(i));
            }
            None => {}
        }
    }
    for (_, i) in lo.into_iter().chain(hi) {
        keep[i] = true;
    }
    if n < 3 {
        return;
    }
    // A bucket per kept point between the first and the last; bucket `r` is
    // `edge(r)..edge(r + 1)`, the last one ending at `n - 1`.
    let edge = |r: usize| (1 + r * (n - 2) / runs).min(n - 1);
    let mut prev = (0.0, ys[0].unwrap_or(0.0));
    for r in 0..runs {
        let (lo, hi) = (edge(r), edge(r + 1));
        if lo >= hi {
            continue;
        }
        // The next bucket's average, the third corner of each triangle; the last record's
        // place after the last bucket.
        let next =
            average(ys, hi, edge(r + 2).max(hi + 1).min(n)).unwrap_or((n as f64 - 1.0, prev.1));
        let mut best: Option<(f64, usize)> = None;
        for (i, y) in ys.iter().enumerate().take(hi).skip(lo) {
            let Some(y) = y else { continue };
            let area =
                ((prev.0 - next.0) * (y - prev.1) - (prev.0 - i as f64) * (next.1 - prev.1)).abs();
            if best.is_none_or(|b| area > b.0) {
                best = Some((area, i));
            }
        }
        if let Some((_, i)) = best {
            keep[i] = true;
            prev = (i as f64, ys[i].unwrap_or(0.0));
        }
    }
}

/// Keep a null of `ys` wherever one lies between two of its values kept and no null between
/// them is kept, so a line never bridges a gap: the first such null.
fn keep_breaks(ys: &[Option<f64>], keep: &mut [bool]) {
    // Whether the line is broken since the last value kept, and the first null not kept since.
    let (mut broken, mut gap) = (true, None);
    for (i, y) in ys.iter().enumerate().take(keep.len()) {
        match (y, keep[i]) {
            (None, true) => (broken, gap) = (true, None),
            (None, false) if !broken && gap.is_none() => gap = Some(i),
            (Some(_), true) => {
                if let Some(g) = gap.take() {
                    keep[g] = true;
                }
                broken = false;
            }
            _ => {}
        }
    }
}

/// The average place and value of the records `lo..hi` that have one.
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

/// Which dots to keep: the first in each cell of a square grid over the dots' extent. A kept
/// record draws a dot for every series, so with `k` series each has `budget / k²` cells: no
/// more than `budget` dots in all.
fn cells(data: &ChartData, budget: usize) -> Vec<bool> {
    let k = data.series.len().max(1);
    let per = budget / (k * k);
    let side = (per as f64).sqrt().floor().max(1.0);
    let xs = extent(data.xs.iter().flatten().copied()).unwrap_or((0.0, 0.0));
    let ys = extent((data.series.iter()).flat_map(|s| s.values.iter().flatten().copied()))
        .unwrap_or((0.0, 0.0));
    let cell = |v: f64, (lo, hi): (f64, f64)| {
        let at = share_of(v, lo, hi).unwrap_or(0.0);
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
