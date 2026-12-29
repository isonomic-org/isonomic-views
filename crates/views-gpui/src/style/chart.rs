// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The steps charts draw with beyond their series colors: a heat map's sequential palette.

use ui::Hsla;

/// How many steps a heat map's sequential palette has.
pub const HEAT_STEPS: usize = 5;

/// Step `share` (0 to 1) of the sequential palette of `base` on `background`: the series
/// color laid over the background at one of [`HEAT_STEPS`] strengths, the lowest value the
/// faintest step and the highest the full color.
pub fn sequential(background: Hsla, base: Hsla, share: f32) -> Hsla {
    let steps = HEAT_STEPS as f32;
    let k = (share.clamp(0., 1.) * steps).ceil().clamp(1., steps);
    background.blend(base.opacity(k / steps))
}
