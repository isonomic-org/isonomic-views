// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The generator `random()`, `randomInt()` and `shuffle()` draw from. The host gives the
//! seed (see [`crate::Host::random_seed`]), so the same seed gives the same draws, in tests
//! and in a replay. A number is drawn only while an action runs; a formula the view draws
//! with gets none, so nothing on screen changes from one frame to the next by chance.

use crate::Runtime;

impl Runtime {
    /// The next number in `[0, 1)`, or none when the host gives no seed.
    pub(crate) fn next_random(&self) -> Option<f64> {
        let state = match self.more.rng.get() {
            Some(s) => s,
            None => self.host.random_seed()?,
        };
        let (next, out) = splitmix(state);
        self.more.rng.set(Some(next));
        // The top 53 bits make a double in [0, 1) with every value equally likely.
        Some((out >> 11) as f64 / (1u64 << 53) as f64)
    }
}

/// One step of SplitMix64: the next state and the number it gives.
fn splitmix(state: u64) -> (u64, u64) {
    let next = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = next;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (next, z ^ (z >> 31))
}
