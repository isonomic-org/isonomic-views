// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Helpers for the overlay focus and key tests: a view in a pane that contains its popups or
//! lets them reach over the window, which control has the focus, and the tooltip shown.

#![allow(dead_code)]

use std::time::Duration;

use crate::field_support::*;
use ui::{Bounds, Pixels, Role};

/// Both ways a pane shows its popups: contained (drawn inside the pane), then over the window.
pub const MODES: [bool; 2] = [true, false];

/// `src` in a pane that contains its popups or not.
pub fn shown(src: &str, contained: bool) -> Shown {
    let host = if contained {
        FixtureHost::default().contained()
    } else {
        FixtureHost::default()
    };
    Shown::with(src, host)
}

/// The name of a mode, for messages.
pub fn mode(contained: bool) -> &'static str {
    if contained { "contained" } else { "window" }
}

/// Whether the `nth` `tag` control has the keyboard focus: the text input of a field, else
/// the control's own element.
pub fn has_focus(s: &mut Shown, tag: &str, nth: usize) -> bool {
    let id = s.node(tag, nth);
    let pane = s.pane.clone();
    let field = s.cx.update_window(s.h, |_, window, cx| {
        let p = pane.read(cx);
        if let Some(i) = p.input(id) {
            return Some(ui::Focusable::focus_handle(i.read(cx), cx).is_focused(window));
        }
        p.text_area(id)
            .map(|a| ui::Focusable::focus_handle(a.read(cx), cx).is_focused(window))
    });
    if let Some(f) = field.expect("window") {
        return f;
    }
    let eid = s.eid(tag, nth);
    s.window(move |window, _| window.try_find(eid))
        .is_some_and(|e| e.focused() == Some(true))
}

/// Every tooltip drawn in the last frame: its label and bounds.
pub fn tips(s: &mut Shown) -> Vec<(String, Bounds<Pixels>)> {
    s.window(|window, _| {
        ui::base::test_support::snapshots(window)
            .into_iter()
            .filter(|e| e.role() == Some(Role::Tooltip) && e.visible())
            .map(|e| (e.label().unwrap_or_default().to_string(), e.bounds()))
            .collect()
    })
}

/// Move the fake clock past the window's tooltip delay; nothing waits on a real timer.
pub fn wait(s: &mut Shown) {
    s.cx.advance_clock(Duration::from_secs(2));
    s.cx.run_until_parked();
    s.frames();
}

/// Deliver the frames the pane asked for, as the window would.
pub fn next_frames(s: &mut Shown) {
    for _ in 0..3 {
        s.window(|window, cx| window.simulate_next_frame(cx));
    }
}

/// Press `key` `n` times.
pub fn keys(s: &mut Shown, key: &str, n: usize) {
    for _ in 0..n {
        s.key(key);
    }
}
