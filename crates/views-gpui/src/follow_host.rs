// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The host's context, followed each frame: the reader's locale and words for what the pane
//! draws, the light or dark look, text scale and reduced motion the host asks for, and back
//! to the runtime how the view is shown, for the `host` scope.

use ui::Context;

use crate::{ViewPane, style};

/// What the host's context asked of the presentation: dark, text scale, reduced motion.
pub(crate) type Asked = (Option<bool>, Option<f32>, Option<bool>);

impl ViewPane {
    /// Read the host's context from the last tick. A presentation it asks for is set for the
    /// app once per change, after this frame, so it shows in the next one; a field it leaves
    /// open keeps what the app shows.
    pub(crate) fn follow_host(&mut self, cx: &mut Context<Self>) {
        let ctx = self.rt.context();
        crate::reader::set(self.rt.words(), ctx.locale());
        let asked: Asked = (ctx.dark, ctx.text_scale, ctx.reduce_motion);
        if self.host_asked != Some(asked) {
            self.host_asked = Some(asked);
            let (dark, scale, reduce) = asked;
            if asked != (None, None, None) {
                cx.defer(move |cx| {
                    if let Some(d) = dark {
                        let look = if d {
                            style::Appearance::Dark
                        } else {
                            style::Appearance::Light
                        };
                        if style::appearance(cx) != look {
                            style::set_appearance(look, cx);
                        }
                    }
                    if let Some(s) = scale.filter(|s| *s != style::text_scale(cx)) {
                        style::set_text_scale(s, cx);
                    }
                    if let Some(r) = reduce.filter(|r| *r != style::reduce_motion(cx)) {
                        style::set_reduce_motion(r, cx);
                    }
                });
            }
        }
        let dark = style::appearance(cx) == style::Appearance::Dark;
        let scale = style::text_scale(cx);
        self.rt.shown_as(dark, scale, style::reduce_motion(cx));
    }
}
