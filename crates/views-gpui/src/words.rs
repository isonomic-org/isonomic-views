// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tone and palette words an expression gives. A word outside the list draws as the
//! fallback (the neutral tone, the first chart color) and leaves a `bad-value` warning on
//! the node that names the word and the fallback. A literal word is the validator's.

use views_catalog::TONES;
use views_ir::NodeId;
use views_runtime::{Frame, PALETTE};

use crate::ViewPane;

/// Words every tone prop also takes: `Text` has a default and a muted tone.
const MORE_TONES: &[&str] = &["default", "muted"];

impl ViewPane {
    /// The tone `prop` names, checked when an expression gives it.
    pub(crate) fn tone_word(&self, id: NodeId, prop: &str, frame: &Frame) -> Option<String> {
        self.rt.checked_text(id, prop, frame, |w| {
            let known = TONES.contains(&w) || MORE_TONES.contains(&w);
            (!known).then(|| {
                (
                    format!("'{w}' is not a tone; neutral is drawn"),
                    format!("use one of {}", TONES.join(", ")),
                )
            })
        })
    }

    /// The palette color `prop` names, checked when an expression gives it.
    pub(crate) fn palette_word(&self, id: NodeId, prop: &str, frame: &Frame) -> Option<String> {
        self.rt.checked_text(id, prop, frame, |w| {
            (!PALETTE.contains(&w)).then(|| {
                (
                    format!("'{w}' is not a palette color; chart-1 is drawn"),
                    format!("use one of {}", PALETTE.join(", ")),
                )
            })
        })
    }
}
