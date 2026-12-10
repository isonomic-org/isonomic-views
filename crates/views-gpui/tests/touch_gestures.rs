// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Raw finger events through the window's own gesture recognition, into a contained pane: a
//! touch that might still become a scroll is held back, and only counts as a press when the
//! finger lifts where it went down. A touch that travels is a scroll and presses nothing, and
//! a finger resting long enough for a long press still taps when it lifts.
//!
//! The long press waits on the test clock, which moves only when a test moves it: no real
//! timer runs and no test reads the wall clock. What the recognition reads of the wall clock
//! (how far apart two taps are, how fast a finger moved) cannot change what these cases see:
//! each window gets one tap at most, and a scroll presses nothing at any speed.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

mod contained_support;
mod runner;

use std::time::Duration;

use contained_support::{Shown, views::TAPS};
use ui::{InputEvent, Pixels, Point, TouchEvent, TouchId, TouchPhase, point, px};
use views_gpui::Value;

/// A contained pane with one button that counts its presses, and the button's middle.
fn taps() -> (Shown, Point<Pixels>) {
    let mut s = Shown::with(TAPS, true, false);
    let id = s.eid("Button", 0);
    let b =
        s.cx.update_window(s.h, |_, window, _| {
            ui::test::TestWindowExt::find(window, id).bounds()
        })
        .expect("button");
    (s, b.center())
}

/// One raw finger event, as the platform reports it.
fn finger(s: &mut Shown, phase: TouchPhase, at: Point<Pixels>) {
    s.send(
        TouchEvent {
            id: TouchId(1),
            phase,
            position: at,
            predicted_position: None,
            force: None,
        }
        .to_platform_input(),
    );
}

fn presses(s: &mut Shown) -> Value {
    s.get("local.n")
}

/// A finger that goes down is held back: the button is pressed only when it lifts in place.
fn a_touch_counts_as_a_press_only_when_it_lifts() {
    let (mut s, at) = taps();
    finger(&mut s, TouchPhase::Started, at);
    assert_eq!(
        presses(&mut s),
        Value::Num(0.0),
        "held back while it could scroll"
    );
    finger(&mut s, TouchPhase::Moved, at + point(px(3.), px(2.)));
    assert_eq!(
        presses(&mut s),
        Value::Num(0.0),
        "a small move is still held back"
    );
    finger(&mut s, TouchPhase::Ended, at + point(px(3.), px(2.)));
    assert_eq!(presses(&mut s), Value::Num(1.0), "the lift is the press");
}

/// A finger that travels past the slop is a scroll: nothing is pressed, also after the time a
/// long press would take.
fn a_touch_that_travels_presses_nothing() {
    let (mut s, at) = taps();
    finger(&mut s, TouchPhase::Started, at);
    finger(&mut s, TouchPhase::Moved, at + point(px(0.), px(40.)));
    s.cx.advance_clock(Duration::from_secs(1));
    s.frames();
    finger(&mut s, TouchPhase::Ended, at + point(px(0.), px(40.)));
    assert_eq!(presses(&mut s), Value::Num(0.0), "a scroll is no press");
}

/// A finger resting past the long-press time is offered as a long press, which the pane holds
/// back without claiming it, so lifting it still taps.
fn a_slow_tap_still_taps() {
    let (mut s, at) = taps();
    finger(&mut s, TouchPhase::Started, at);
    s.cx.advance_clock(Duration::from_secs(1));
    s.frames();
    assert_eq!(presses(&mut s), Value::Num(0.0), "resting is no press yet");
    finger(&mut s, TouchPhase::Ended, at);
    assert_eq!(
        presses(&mut s),
        Value::Num(1.0),
        "the slow tap pressed once"
    );
}

fn main() {
    runner::run(
        "touch_gestures",
        &[
            (
                "a_touch_counts_as_a_press_only_when_it_lifts",
                a_touch_counts_as_a_press_only_when_it_lifts,
            ),
            (
                "a_touch_that_travels_presses_nothing",
                a_touch_that_travels_presses_nothing,
            ),
            ("a_slow_tap_still_taps", a_slow_tap_still_taps),
        ],
    );
}
