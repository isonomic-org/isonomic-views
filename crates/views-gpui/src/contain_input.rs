// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a contained pane holds back of the text input the window would place outside it: the
//! right-click menu of text fields and the touch selection's handles and edit menu.

use ui::{
    AnyElement, Hitbox, HitboxBehavior, IntoElement, LongPressEvent, MouseDownEvent, Styled, canvas,
};

/// A text field whose right-click menu can be turned off.
pub(crate) trait MenuSwitch {
    fn menu(&mut self, on: bool);
}

impl MenuSwitch for ui::component::input::InputState {
    fn menu(&mut self, on: bool) {
        self.set_context_menu_enabled(on);
    }
}

impl MenuSwitch for ui::component::input::TextareaState {
    fn menu(&mut self, on: bool) {
        self.set_context_menu_enabled(on);
    }
}

/// Over everything the pane draws: a touch selection is held back inside the pane, since its
/// handles and edit menu would be placed by the window, outside it. A long press, and a touch
/// double tap, on the pane goes no further than this layer; the press is not claimed, so a slow
/// tap still taps and a rest-then-drag still scrolls. A press on the host's own UI over the
/// pane does not reach the pane's hitbox and is left alone.
pub(crate) fn touch_hold_back() -> AnyElement {
    canvas(
        |b, window, _| window.insert_hitbox(b, HitboxBehavior::Normal),
        |_, hitbox: Hitbox, window, _| {
            let over = hitbox.clone();
            window.on_mouse_event(move |e: &LongPressEvent, phase, window, cx| {
                if phase.capture() && e.phase == ui::TouchPhase::Started && over.is_hovered(window)
                {
                    cx.stop_propagation();
                }
            });
            window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                if phase.capture()
                    && e.click_count >= 2
                    && ui::base::GlobalState::is_touch_press(cx)
                    && hitbox.is_hovered(window)
                {
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}
