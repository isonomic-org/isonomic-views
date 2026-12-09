// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Finger presses on a text field, for `contained.rs`.

use ui::{InputEvent, point, px};

use super::Shown;

/// Hold a finger on the text field and on the text under it.
pub fn long_press_the_words(s: &mut Shown) {
    let field =
        s.cx.update_window(s.h, |_, window, _| {
            ui::test::TestWindowExt::find(window, "input-state").bounds()
        })
        .expect("field");
    let at_field = field.origin + point(px(30.), field.size.height / 2.);
    let at_text = field.origin + point(px(30.), field.size.height + px(18.));
    for at in [at_field, at_text] {
        s.send(
            ui::MouseMoveEvent {
                position: at,
                ..Default::default()
            }
            .to_platform_input(),
        );
        for phase in [ui::TouchPhase::Started, ui::TouchPhase::Ended] {
            s.send(
                ui::LongPressEvent {
                    phase,
                    start_position: at,
                    position: at,
                }
                .to_platform_input(),
            );
        }
    }
}

/// Tap the text field twice with a finger.
pub fn double_tap_the_field(s: &mut Shown) {
    let field =
        s.cx.update_window(s.h, |_, window, _| {
            ui::test::TestWindowExt::find(window, "input-state").bounds()
        })
        .expect("field");
    let at = field.origin + point(px(30.), field.size.height / 2.);
    double_tap_at(s, at);
}

/// Two quick finger taps at a window point.
pub fn double_tap_at(s: &mut Shown, at: ui::Point<ui::Pixels>) {
    s.send(
        ui::MouseMoveEvent {
            position: at,
            ..Default::default()
        }
        .to_platform_input(),
    );
    for count in [1, 2] {
        // A finger goes down: offered as a touch drag first, then its mouse events.
        s.send(
            ui::TouchDragEvent {
                phase: ui::TouchPhase::Started,
                start_position: at,
                position: at,
            }
            .to_platform_input(),
        );
        s.send(
            ui::MouseDownEvent {
                button: ui::MouseButton::Left,
                position: at,
                click_count: count,
                ..Default::default()
            }
            .to_platform_input(),
        );
        s.send(
            ui::MouseUpEvent {
                button: ui::MouseButton::Left,
                position: at,
                click_count: count,
                ..Default::default()
            }
            .to_platform_input(),
        );
    }
}

/// What a long press left: a touch selection in the field, and in the window's text.
pub fn touch_selections(s: &mut Shown) -> (bool, bool) {
    let pane = s.pane.clone();
    s.cx.update_window(s.h, |_, window, cx| {
        let p = pane.read(cx);
        let field = p
            .find("TextField")
            .and_then(|id| p.input(id))
            .is_some_and(|i| i.read(cx).touch_selection().is_some());
        let text = ui::base::TextSelection::touch_selection(window, cx).is_some();
        (field, text)
    })
    .expect("window")
}
