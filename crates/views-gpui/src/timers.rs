// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Frames for the timers of a view. The runtime decides what is due from the host's time;
//! the pane only makes sure a frame happens when the next timer should run.

use std::time::Duration;

use ui::Context;

use crate::ViewPane;

impl ViewPane {
    /// Ask for a frame when the next timer is due. Runs after the view was built, when the
    /// runtime knows which timers are shown. The wait replaces the one of the frame before.
    pub(crate) fn wake_for_timers(&mut self, cx: &mut Context<Self>) {
        let Some(wait) = self.rt.next_tick() else {
            self.wake = None;
            return;
        };
        let wait = Duration::from_secs_f64(wait.clamp(0.0, 3600.0));
        self.wake = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |_, cx| cx.notify());
        }));
    }

    /// How many timers of the view run. For tests and the report.
    #[doc(hidden)]
    pub fn timers(&self) -> usize {
        self.rt.timers()
    }
}
