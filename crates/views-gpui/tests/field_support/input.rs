// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pointer and keyboard helpers of [`Shown`]: presses, hover, raw mouse events, what the
//! last frame registered for a control, focus, keys, typing and reading an input's text.

use ui::{
    Bounds, CursorStyle, ElementId, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Point,
    component::input::InputEvent, test::ElementSnapshot, test::TestWindowExt,
};

use super::Shown;

impl Shown {
    // ----- pointer -----

    /// Press the `nth` `tag` control with the pointer (down and up at its centre).
    /// Text fields, text areas and number fields are not registered under their node's
    /// element ID: use [`Shown::focus`] or [`Shown::write`] for them.
    pub fn press(&mut self, tag: &str, nth: usize) {
        let eid = self.eid(tag, nth);
        self.window(move |window, cx| window.click(eid, cx));
    }

    /// Press part `part` of the `nth` `tag` control: a radio's or a segment's index
    /// (`0usize`), or a named part (`ElementId::Name("help".into())`).
    pub fn press_part(&mut self, tag: &str, nth: usize, part: impl Into<ElementId>) {
        let (eid, part) = (self.eid(tag, nth), part.into());
        self.window(move |window, cx| window.within(eid).click(part, cx));
    }

    /// Press the `nth` `Button` through `ViewPane::press` (its actions, then its form `type`),
    /// without the pointer.
    pub fn press_button(&mut self, nth: usize) {
        let id = self.node("Button", nth);
        self.update(|p, cx| p.press(id, cx));
    }

    /// Press and release at a window point (for parts that are not registered for lookup).
    pub fn press_at(&mut self, at: Point<Pixels>) {
        self.window(move |window, cx| window.drag(at, at, cx));
    }

    /// Move the pointer over the `nth` `tag` control.
    pub fn hover(&mut self, tag: &str, nth: usize) {
        let eid = self.eid(tag, nth);
        self.window(move |window, cx| window.hover(eid, cx));
    }

    /// Move the pointer over part `part` of the `nth` `tag` control.
    pub fn hover_part(&mut self, tag: &str, nth: usize, part: impl Into<ElementId>) {
        let (eid, part) = (self.eid(tag, nth), part.into());
        self.window(move |window, cx| window.within(eid).hover(part, cx));
    }

    /// Send one raw input event, then draw the frames.
    pub fn send(&mut self, input: PlatformInput) {
        self.window(|window, cx| {
            window.dispatch_event(input, cx);
        });
    }

    /// Move the pointer to `at`, with `held` down if a button is held (a drag).
    pub fn move_to(&mut self, at: Point<Pixels>, held: Option<MouseButton>) {
        self.send(PlatformInput::MouseMove(MouseMoveEvent {
            position: at,
            pressed_button: held,
            modifiers: Modifiers::default(),
        }));
    }

    /// Put the left button down at `at` (and keep it down).
    pub fn down(&mut self, at: Point<Pixels>) {
        self.send(PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }));
    }

    /// Let the left button up at `at`.
    pub fn up(&mut self, at: Point<Pixels>) {
        self.send(PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: Modifiers::default(),
            click_count: 1,
        }));
    }

    /// What the last frame registered for the `nth` `tag` control (role, checked, expanded,
    /// value, bounds, focused, disabled, label, cursor).
    pub fn snap(&mut self, tag: &str, nth: usize) -> ElementSnapshot {
        let eid = self.eid(tag, nth);
        self.window(move |window, _| window.find(eid))
    }

    /// The same for part `part` of the control.
    pub fn snap_part(
        &mut self,
        tag: &str,
        nth: usize,
        part: impl Into<ElementId>,
    ) -> ElementSnapshot {
        let (eid, part) = (self.eid(tag, nth), part.into());
        self.window(move |window, _| window.within(eid).find(part))
    }

    /// The cursor the `nth` `tag` control asks for (`None`: it asks for none).
    pub fn cursor(&mut self, tag: &str, nth: usize) -> Option<CursorStyle> {
        self.snap(tag, nth).cursor()
    }

    /// The cursor part `part` of the control asks for.
    pub fn cursor_part(
        &mut self,
        tag: &str,
        nth: usize,
        part: impl Into<ElementId>,
    ) -> Option<CursorStyle> {
        self.snap_part(tag, nth, part).cursor()
    }

    /// Where the `nth` `tag` control was drawn, in window pixels.
    pub fn bounds(&mut self, tag: &str, nth: usize) -> Bounds<Pixels> {
        self.snap(tag, nth).bounds()
    }

    // ----- keyboard and text -----

    /// Put the keyboard focus in the text input or text area of the `nth` `tag` node. For
    /// other controls use [`Shown::tab`] (focus moves in reading order) or a press.
    #[track_caller]
    pub fn focus(&mut self, tag: &str, nth: usize) {
        let (id, pane) = (self.node(tag, nth), self.pane.clone());
        let tag = tag.to_string();
        self.window(move |window, cx| {
            let (input, area) = {
                let p = pane.read(cx);
                (p.input(id), p.text_area(id))
            };
            match (input, area) {
                (Some(i), _) => i.update(cx, |s, cx| s.focus(window, cx)),
                (None, Some(a)) => a.update(cx, |s, cx| s.focus(window, cx)),
                _ => panic!("{tag} number {nth} has no text input; use tab or a press"),
            }
        });
    }

    /// Press a keystroke on what has the focus: "enter", "down", "tab", "shift-tab",
    /// "backspace", "cmd-a"; see [`Shown::secondary`] for the platform modifier.
    ///
    /// Key down and key up are each sent in their own update with the frames drawn after
    /// them, as the platform does. (The window's own `press` and `input` draw a frame inside
    /// the same update, before a field's change event reaches the pane, so the bound value
    /// overwrites the text; a key up in the same update as its key down also loses it.)
    #[track_caller]
    pub fn key(&mut self, key: &str) {
        let k = self.cx.update(|cx| {
            Keystroke::parse_with_os(key, cx.platform_info().os)
                .unwrap_or_else(|e| panic!("bad keystroke {key:?}: {e}"))
        });
        self.send_key(k);
    }

    fn send_key(&mut self, k: Keystroke) {
        let down = k.clone();
        self.window(move |window, cx| {
            if matches!(down.key.as_str(), "enter" | "tab") {
                // Enter and Tab run their bindings only; they insert no text.
                window.dispatch_event(
                    PlatformInput::KeyDown(KeyDownEvent {
                        keystroke: down,
                        is_held: false,
                        prefer_character_input: false,
                    }),
                    cx,
                );
            } else {
                window.dispatch_keystroke(down, cx);
            }
        });
        self.window(move |window, cx| {
            window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke: k }), cx);
        });
    }

    /// Move the focus to the next control ("tab").
    pub fn tab(&mut self) {
        self.window(|window, cx| window.focus_next(cx));
    }

    /// Type `text` into what has the focus, one character at a time, each in its own update
    /// with the frames drawn after it (see [`Shown::key`]). "\n" is sent as Enter.
    pub fn type_text(&mut self, text: &str) {
        for ch in text.chars() {
            if ch == '\n' {
                self.key("enter");
                continue;
            }
            let ch = ch.to_string();
            let mut k = self.cx.update(|cx| {
                Keystroke::parse_with_os(&ch, cx.platform_info().os)
                    .expect("a character is a keystroke")
            });
            k.key_char = Some(ch);
            self.send_key(k);
        }
    }

    /// Focus the `nth` `tag` field and replace what it holds with `text` in one change, as
    /// the existing tests do (faster than typing; fires one change event).
    #[track_caller]
    pub fn write(&mut self, tag: &str, nth: usize, text: &str) {
        let (id, text) = (self.node(tag, nth), text.to_string());
        let (pane, tag) = (self.pane.clone(), tag.to_string());
        self.window(move |window, cx| {
            let (input, area) = {
                let p = pane.read(cx);
                (p.input(id), p.text_area(id))
            };
            if let Some(i) = input {
                i.update(cx, |s, cx| {
                    s.focus(window, cx);
                    s.set_value(text, window, cx);
                    cx.emit(InputEvent::Change);
                });
            } else if let Some(a) = area {
                a.update(cx, |s, cx| {
                    s.focus(window, cx);
                    s.set_value(text, window, cx);
                    cx.emit(InputEvent::Change);
                });
            } else {
                panic!("{tag} number {nth} has no text input");
            }
        });
    }

    /// The text the `nth` `tag` field's input (or text area) holds now.
    #[track_caller]
    pub fn text(&mut self, tag: &str, nth: usize) -> String {
        let id = self.node(tag, nth);
        self.read(|p, cx| {
            if let Some(i) = p.input(id) {
                i.read(cx).value().to_string()
            } else if let Some(a) = p.text_area(id) {
                a.read(cx).value().to_string()
            } else {
                panic!("{tag} number {nth} has no text input")
            }
        })
    }

    /// True when the `nth` `tag` field's input hides what it holds (a password).
    pub fn masked(&mut self, tag: &str, nth: usize) -> bool {
        let id = self.node(tag, nth);
        self.read(|p, cx| {
            let input = p.input(id).expect("input");
            input.read(cx).presentation().is_masked()
        })
    }
}
