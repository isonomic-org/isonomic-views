// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The same notification twice in a row collapses: a `notify` with the text and tone of the
//! one still shown replaces it, with a count, and its time starts again, instead of stacking a
//! copy. In a contained pane and over the window alike.

use ui::Context;
use views_runtime::Tone;

use crate::{ViewPane, style};

/// The newest notification while it is shown: its text, tone and count, and which showing of
/// it this is.
#[derive(Default)]
pub(crate) struct Newest {
    pub note: Option<(String, Tone, u32)>,
    /// Counts each `notify` shown, so the time of an older one does not end a newer one.
    pub seq: u64,
    /// The `seq` that began the newest run of the same text.
    pub first: u64,
}

impl ViewPane {
    /// The text of the newest notification while it is shown. For tests and the report.
    #[doc(hidden)]
    pub fn newest_note(&self) -> Option<String> {
        self.newest.note.as_ref().map(|(t, _, _)| t.clone())
    }

    /// Note a notification about to be shown: its text as shown (with its count once it
    /// repeats) and the `seq` of the run it belongs to, which names it over the window.
    pub(crate) fn note_run(
        &mut self,
        text: &str,
        tone: Tone,
        cx: &mut Context<Self>,
    ) -> (String, u64) {
        let n = &mut self.newest;
        n.seq += 1;
        let count = match &mut n.note {
            Some((t, k, c)) if t == text && *k == tone => {
                *c += 1;
                *c
            }
            _ => {
                n.note = Some((text.to_string(), tone, 1));
                n.first = n.seq;
                1
            }
        };
        let seq = n.seq;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(style::notification_time())
                .await;
            let _ = this.update(cx, |pane, _| {
                if pane.newest.seq == seq {
                    pane.newest.note = None;
                }
            });
        })
        .detach();
        let shown = if count > 1 {
            format!("{text} ({count})")
        } else {
            text.to_string()
        };
        (shown, self.newest.first)
    }
}
