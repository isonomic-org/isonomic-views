// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a contained pane holds back of the text input the window would place outside it: the
//! right-click menu of text fields and the touch selection's handles and edit menu.

use std::{cell::RefCell, rc::Rc};

use ui::{
    AnyElement, App, Bounds, Hitbox, HitboxBehavior, IntoElement, LongPressEvent, MouseDownEvent,
    Pixels, Styled, canvas,
};

/// Where each text field of the pane is drawn, read when a press comes.
pub(crate) type Fields = Rc<RefCell<Vec<Rc<dyn Fn(&App) -> Option<Bounds<Pixels>>>>>>;

/// A text field whose right-click menu can be turned off.
pub(crate) trait MenuSwitch {
    fn menu(&mut self, on: bool);
    /// Where the field is drawn in the window.
    fn bounds(&self) -> Bounds<Pixels>;
}

impl MenuSwitch for ui::component::input::InputState {
    fn menu(&mut self, on: bool) {
        self.set_context_menu_enabled(on);
    }
    fn bounds(&self) -> Bounds<Pixels> {
        self.input_bounds()
    }
}

impl MenuSwitch for ui::component::input::TextareaState {
    fn menu(&mut self, on: bool) {
        self.set_context_menu_enabled(on);
    }
    fn bounds(&self) -> Bounds<Pixels> {
        self.input_bounds()
    }
}

/// Over everything the pane draws: a touch selection is held back inside the pane, since its
/// handles and edit menu would be placed by the window, outside it. A long press on the pane
/// goes no further than this layer; the press is not claimed, so a slow tap still taps and a
/// rest-then-drag still scrolls. A finger's second quick press selects no text: it reaches
/// buttons and rows as before, with the window's text selection told to leave it, and only a
/// press on a text field (whose own word selection would open the edit menu) goes no further.
/// A press on the host's own UI over the pane does not reach the pane's hitbox and is left
/// alone.
pub(crate) fn touch_hold_back(fields: Fields) -> AnyElement {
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
                if !(phase.capture()
                    && e.click_count >= 2
                    && ui::base::GlobalState::is_touch_press(cx)
                    && hitbox.is_hovered(window))
                {
                    return;
                }
                ui::base::GlobalState::suppress_text_selection(cx);
                let on_field = fields
                    .borrow()
                    .iter()
                    .any(|f| f(cx).is_some_and(|b| b.contains(&e.position)));
                if on_field {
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
