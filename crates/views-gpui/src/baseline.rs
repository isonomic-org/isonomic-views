// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Comparing a shot with an approved one. Two renderers, or two drivers, draw the soft edges
//! of text and curves a few levels apart; a compare that counts those fails for nothing. A
//! pixel counts as changed when a channel moves by more than `per_pixel`, unless, with
//! `skip_edges`, its new colour lies within the colours around it in the other shot, which is
//! what anti-aliasing does and a real change in a flat area does not. The clock of a shot is
//! [`crate::fixtures::SAMPLE_TIME`]; [`crate::headless::missing_fonts`] says when a run would
//! fall back on other fonts.

use image::RgbaImage;

/// How far two shots may differ and still be the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tolerance {
    /// Largest change of one channel (0 to 255) that is not a change.
    pub per_pixel: u8,
    /// Most changed pixels a shot may have and still pass.
    pub max_pixels: usize,
    /// Leave out pixels that differ only as anti-aliasing does.
    pub skip_edges: bool,
}

/// Every pixel counts.
pub const STRICT: Tolerance = Tolerance {
    per_pixel: 0,
    max_pixels: 0,
    skip_edges: false,
};

/// Against baselines made on the same renderer and fonts: soft edges are left out.
pub const SAME_SETUP: Tolerance = Tolerance {
    per_pixel: 8,
    max_pixels: 0,
    skip_edges: true,
};

/// What a compare found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Diff {
    pub changed_pixels: usize,
    /// More pixels changed than the tolerance allows, or the sizes differ.
    pub changed: bool,
}

/// Compare `shot` with the approved `base`. Shots of different sizes differ everywhere.
pub fn compare(base: &RgbaImage, shot: &RgbaImage, tol: &Tolerance) -> Diff {
    if base.dimensions() != shot.dimensions() {
        let (w, h) = base.dimensions().max(shot.dimensions());
        return Diff {
            changed_pixels: (w * h) as usize,
            changed: true,
        };
    }
    let (w, h) = base.dimensions();
    let mut changed = 0;
    for y in 0..h {
        for x in 0..w {
            let (a, b) = (base.get_pixel(x, y).0, shot.get_pixel(x, y).0);
            if near(a, b, tol.per_pixel) {
                continue;
            }
            if tol.skip_edges
                && within(shot, x, y, a, tol.per_pixel)
                && within(base, x, y, b, tol.per_pixel)
            {
                continue;
            }
            changed += 1;
        }
    }
    Diff {
        changed_pixels: changed,
        changed: changed > tol.max_pixels,
    }
}

fn near(a: [u8; 4], b: [u8; 4], by: u8) -> bool {
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= by)
}

/// Whether `colour` lies, channel by channel, within the colours of the eight pixels around
/// `(x, y)` in `img`, widened by `by`, and those are not flat: an edge.
fn within(img: &RgbaImage, x: u32, y: u32, colour: [u8; 4], by: u8) -> bool {
    let (w, h) = img.dimensions();
    let mut lo = [u8::MAX; 4];
    let mut hi = [u8::MIN; 4];
    for ny in y.saturating_sub(1)..=(y + 1).min(h - 1) {
        for nx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
            if (nx, ny) == (x, y) {
                continue;
            }
            for (c, v) in img.get_pixel(nx, ny).0.into_iter().enumerate() {
                lo[c] = lo[c].min(v);
                hi[c] = hi[c].max(v);
            }
        }
    }
    // A shot of one pixel has no neighbours: nothing is an edge.
    let edge = (0..4).any(|c| hi[c] > lo[c] && hi[c] - lo[c] > by);
    edge && (0..4)
        .all(|c| colour[c] >= lo[c].saturating_sub(by) && colour[c] <= hi[c].saturating_add(by))
}
