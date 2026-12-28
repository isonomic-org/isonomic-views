// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! How the host wants every view presented, beyond light and dark: the reading direction,
//! the text scale and whether motion is reduced. Each is one setting for the whole app, like
//! [`super::set_appearance`]; a view can still set `dir` on a subtree.
//!
//! The text scale multiplies every size token: the spacing scale ([`super::step`] and
//! [`super::size`]) and the base text size, which every text size is relative to. The
//! scale is kept per UI thread, as the app's windows are.

use std::{cell::Cell, time::Duration};

use ui::{
    App,
    base::{LayoutDirection, ReduceMotionPreference, set_reduce_motion_preference},
    px,
};

use super::{base_text, fast_motion, set_base_text};

/// The smallest and the largest text scale, as the runtime holds a host's to.
pub use views_runtime::TEXT_SCALES;

thread_local! {
    static SCALE: Cell<f32> = const { Cell::new(1.0) };
    /// The base text size the app had before a scale was set, so scales do not compound.
    static BASE: Cell<Option<f32>> = const { Cell::new(None) };
    /// The direction of the subtree being built, and whether a subtree around it reads
    /// right to left (so a left-to-right one inside must say so).
    static DIR: Cell<Dir> = const { Cell::new(Dir { rtl: false, mixed: false }) };
}

/// The direction state of the subtree being built (see [`enter_dir`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Dir {
    pub rtl: bool,
    pub mixed: bool,
}

/// Whether the subtree being built reads right to left.
pub(crate) fn rtl() -> bool {
    DIR.with(Cell::get).rtl
}

/// Whether text in the subtree being built must be aligned to its start explicitly: it
/// reads right to left, or a subtree around it does.
pub(crate) fn aligned() -> bool {
    let d = DIR.with(Cell::get);
    d.rtl || d.mixed
}

/// Whether views are shown at a text scale other than 1 (see [`set_text_scale`]).
pub(crate) fn scaled() -> bool {
    BASE.with(Cell::get).is_some() && scale() != 1.0
}

/// Start a frame in the app's direction, at the text scale. Returns the state to restore.
pub(crate) fn begin_dir(window: &mut ui::Window, cx: &App) -> Dir {
    // Text sizes are relative to the window's base size, which the library's root keeps at
    // the theme's text size; once a scale was set, the pane keeps it so too.
    if BASE.with(Cell::get).is_some() {
        window.set_rem_size(base_text(cx));
    }
    let rtl = direction(cx).is_rtl();
    DIR.with(|d| d.replace(Dir { rtl, mixed: rtl }))
}

/// Build a subtree in `rtl` (or in the current direction when None). Returns the state to
/// give [`restore_dir`] when the subtree is done.
pub(crate) fn enter_dir(rtl: Option<bool>) -> Dir {
    DIR.with(|d| {
        let old = d.get();
        if let Some(rtl) = rtl {
            d.set(Dir {
                rtl,
                mixed: old.mixed || old.rtl || rtl,
            });
        }
        old
    })
}

pub(crate) fn restore_dir(old: Dir) {
    DIR.with(|d| d.set(old));
}

/// The text scale of this thread's views, which sizes multiply by.
pub(crate) fn scale() -> f32 {
    SCALE.with(Cell::get)
}

/// The direction views read and are laid out in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Left to right, the default.
    #[default]
    Ltr,
    /// Right to left: rows run from the right, text is aligned to the right and arrows that
    /// point along the line point the other way. Charts and code keep their direction.
    Rtl,
}

impl Direction {
    /// The direction of a language tag such as `ar-EG`, `he` or `en-US`.
    pub fn of_locale(locale: &str) -> Direction {
        match LayoutDirection::from_locale(locale) {
            LayoutDirection::Rtl => Direction::Rtl,
            LayoutDirection::Ltr => Direction::Ltr,
        }
    }

    /// `"ltr"` or `"rtl"`, as a view writes it in `dir`. Anything else is no direction.
    pub fn parse(word: &str) -> Option<Direction> {
        match word {
            "ltr" => Some(Direction::Ltr),
            "rtl" => Some(Direction::Rtl),
            _ => None,
        }
    }

    pub fn is_rtl(self) -> bool {
        self == Direction::Rtl
    }
}

/// Lay out every view in this direction, and every component of the library with it. Every
/// window is drawn again.
pub fn set_direction(direction: Direction, cx: &mut App) {
    let d = match direction {
        Direction::Ltr => LayoutDirection::Ltr,
        Direction::Rtl => LayoutDirection::Rtl,
    };
    d.set_global(cx);
}

/// The direction views are laid out in now.
pub fn direction(cx: &App) -> Direction {
    if LayoutDirection::global(cx).is_rtl() {
        Direction::Rtl
    } else {
        Direction::Ltr
    }
}

/// Show every view at `scale` times its size: 2.0 is 200 percent. The scale is held to
/// [`TEXT_SCALES`]; a scale that is not a number is 1. Layouts reflow at the new size.
pub fn set_text_scale(scale: f32, cx: &mut App) {
    let (lo, hi) = TEXT_SCALES;
    let scale = if scale.is_finite() {
        scale.clamp(lo, hi)
    } else {
        1.0
    };
    let base = match BASE.with(Cell::get) {
        Some(b) => b,
        None => {
            let b = f32::from(base_text(cx));
            BASE.with(|c| c.set(Some(b)));
            b
        }
    };
    SCALE.with(|s| s.set(scale));
    // The theme refreshes every window when it changes.
    set_base_text(px(base * scale), cx);
    cx.refresh_windows();
}

/// The text scale views are shown at now.
pub fn text_scale(_cx: &App) -> f32 {
    scale()
}

/// Reduce motion in every view, or let it move, whatever the system says. Transitions then
/// end at once and spinners and shimmers stand still. The change holds from the next frame,
/// also for a transition that is running.
pub fn set_reduce_motion(reduce: bool, cx: &mut App) {
    let p = if reduce {
        ReduceMotionPreference::Reduce
    } else {
        ReduceMotionPreference::Allow
    };
    set_reduce_motion_preference(p, cx);
    cx.refresh_windows();
}

/// Follow the system's reduced-motion setting again.
pub fn follow_system_motion(cx: &mut App) {
    set_reduce_motion_preference(ReduceMotionPreference::System, cx);
    cx.refresh_windows();
}

/// Whether motion is reduced now.
pub fn reduce_motion(cx: &App) -> bool {
    cx.reduce_motion()
}

/// How long a node that appears takes to fade in: the theme's fast motion token, or nothing
/// while motion is reduced.
pub fn enter_time(cx: &App) -> Duration {
    if cx.reduce_motion() {
        Duration::ZERO
    } else {
        fast_motion(cx)
    }
}
