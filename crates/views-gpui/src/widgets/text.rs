// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text fields and text areas: their state, the password mask, typing and Enter.

use ui::{
    AnyElement, App, AppContext, Context, Entity, EntityInputHandler, IntoElement, Window,
    component::input::{Input, InputContentType, InputEvent, InputState, Textarea, TextareaState},
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{
    ViewPane,
    pane::{Held, Slot},
};

impl ViewPane {
    pub(super) fn text_input(
        &mut self,
        id: NodeId,
        frame: &Frame,
        multi: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        // A field holds at most the text limit, whatever the state holds.
        let held = self.rt.eval(id, "bind", frame).to_text();
        let want = views_runtime::cut_text(&held, self.rt.max_text()).to_string();
        // A field with no `bind` keeps what is typed in it, cut to the text limit.
        let loose = !self.rt.has(id, "bind");
        let placeholder = self.s(id, "placeholder", frame).unwrap_or_default();
        let disabled = self.flag(id, "disabled", frame);
        let read_only = self.flag(id, "readOnly", frame);
        self.note(id, frame, &want);
        let rows = (self.num(id, "rows", frame))
            .filter(|n| !n.is_nan())
            .unwrap_or(3.0)
            .clamp(1.0, 20.0) as usize;
        let wanted = (placeholder.clone(), rows);
        if multi {
            if !self.held.contains_key(&key) {
                self.given.insert(key.clone(), wanted.clone());
                let w = want.clone();
                let state = cx.new(|cx| {
                    TextareaState::new(window, cx)
                        .rows(rows)
                        .placeholder(placeholder.clone())
                        .default_value(w)
                });
                let f = frame.clone();
                let sub = cx.subscribe_in(
                    &state,
                    window,
                    move |this, st, ev: &InputEvent, window, cx| {
                        let v = Value::str(st.read(cx).value());
                        match ev {
                            InputEvent::Change => this.text_changed(id, &f, v, cx),
                            InputEvent::PressEnter {
                                secondary: true, ..
                            } if !composing(st, window, cx) => this.submit(id, &f, v, cx),
                            InputEvent::Focus => this.focused(id, &f, true, v, cx),
                            InputEvent::Blur => this.focused(id, &f, false, v, cx),
                            _ => {}
                        }
                    },
                );
                self.held.insert(
                    key.clone(),
                    Held {
                        slot: Slot::Area(state),
                        _subs: vec![sub],
                    },
                );
            }
            let Some(Held {
                slot: Slot::Area(state),
                ..
            }) = self.held.get(&key)
            else {
                return div().into_any_element();
            };
            let state = state.clone();
            let want = self.shows(loose, &state.read(cx).value(), want);
            if state.read(cx).value().as_ref() != want && !marked(&state, window, cx) {
                state.update(cx, |s, cx| s.set_value(want.clone(), window, cx));
            }
            if self.given.get(&key) != Some(&wanted) {
                state.update(cx, |s, cx| {
                    s.set_placeholder(placeholder.clone(), window, cx);
                    s.set_rows(rows, cx);
                });
                self.given.insert(key.clone(), wanted);
            }
            let invalid = self.invalid(id, frame);
            self.menu_inside(&state, cx);
            let mut e = Textarea::new(&state)
                .disabled(disabled)
                .readonly(read_only)
                .invalid(invalid);
            if let Some(name) = self.name(id, frame) {
                e = e.accessibility_label(name);
            }
            if let Some(d) = self.described(id, frame) {
                e = e.description(d);
            }
            return e.into_any_element();
        }
        if !self.held.contains_key(&key) {
            self.given.insert(key.clone(), wanted.clone());
            let w = want.clone();
            let state = cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(placeholder.clone())
                    .default_value(w)
            });
            let f = frame.clone();
            let sub = cx.subscribe_in(
                &state,
                window,
                move |this, st, ev: &InputEvent, window, cx| {
                    let v = Value::str(st.read(cx).value());
                    match ev {
                        InputEvent::Change => this.text_changed(id, &f, v, cx),
                        InputEvent::PressEnter { .. } if composing(st, window, cx) => {}
                        InputEvent::PressEnter { .. } => this.submit(id, &f, v, cx),
                        InputEvent::Focus => this.focused(id, &f, true, v, cx),
                        InputEvent::Blur => this.focused(id, &f, false, v, cx),
                    }
                },
            );
            self.held.insert(
                key.clone(),
                Held {
                    slot: Slot::Input(state),
                    _subs: vec![sub],
                },
            );
        }
        let Some(Held {
            slot: Slot::Input(state),
            ..
        }) = self.held.get(&key)
        else {
            return div().into_any_element();
        };
        let state = state.clone();
        let want = self.shows(loose, &state.read(cx).value(), want);
        // Text an input method is composing is not in the state yet; it stays.
        if state.read(cx).value().as_ref() != want && !marked(&state, window, cx) {
            state.update(cx, |s, cx| s.set_value(want.clone(), window, cx));
        }
        if self.given.get(&key) != Some(&wanted) {
            state.update(cx, |s, cx| {
                s.set_placeholder(placeholder.clone(), window, cx)
            });
            self.given.insert(key.clone(), wanted);
        }
        let invalid = self.invalid(id, frame);
        let kind = self.s(id, "type", frame);
        self.mask(
            &key,
            &state,
            kind.as_deref() == Some("password"),
            window,
            cx,
        );
        self.menu_inside(&state, cx);
        let mut e = Input::new(&state)
            .disabled(disabled)
            .readonly(read_only)
            .invalid(invalid);
        if let Some(name) = self.name(id, frame) {
            e = e.accessibility_label(name);
        }
        if let Some(d) = self.described(id, frame) {
            e = e.description(d);
        }
        match kind.as_deref() {
            Some("password") => e.mask_toggle().content_type(InputContentType::Password),
            Some("email") => e.content_type(InputContentType::EmailAddress),
            Some("url") => e.content_type(InputContentType::Url),
            Some("tel") => e.content_type(InputContentType::TelephoneNumber),
            Some("search") => e.search(true),
            _ => e,
        }
        .into_any_element()
    }

    /// What a field shows: `want` from its `bind`, or for a `loose` field (no `bind`)
    /// `holds`, what it holds, cut to the text limit.
    fn shows(&self, loose: bool, holds: &str, want: String) -> String {
        if loose {
            views_runtime::cut_text(holds, self.rt.max_text()).to_string()
        } else {
            want
        }
    }

    /// Hide what a password field holds, and show it again when the field stops being one.
    /// Only a change of `type` moves the mask, so the reader's own show/hide button holds.
    fn mask(
        &mut self,
        key: &crate::pane::StateKey,
        state: &ui::Entity<InputState>,
        password: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if password != self.masked.contains(key) {
            state.update(cx, |s, cx| s.set_masked(password, window, cx));
            if password {
                self.masked.insert(key.clone());
            } else {
                self.masked.remove(key);
            }
        }
    }

    /// Enter in a field: store what it holds, then run `onSubmit` with it, or submit the
    /// form around a field that has none.
    fn submit(&mut self, id: NodeId, f: &Frame, v: Value, cx: &mut Context<Self>) {
        if self.flag(id, "disabled", f) {
            return;
        }
        let v = self.rt.fit_text(v).0;
        if !self.rt.has(id, "onSubmit") {
            // A field without its own submits the form it stands in.
            if self.form_of.contains_key(&self.key(id, f)) {
                self.text_changed(id, f, v, cx);
                self.submit_form(id, f, cx);
            }
            return;
        }
        self.text_changed(id, f, v.clone(), cx);
        self.fire(id, "onSubmit", f, v, cx);
    }

    fn text_changed(&mut self, id: NodeId, f: &Frame, v: Value, cx: &mut Context<Self>) {
        // What is typed or pasted past the text limit is cut; the field then shows the cut.
        // `write_bind` cuts it again and reports the cut.
        let (fit, cut) = self.rt.fit_text(v.clone());
        if cut {
            cx.notify();
        }
        if self.rt.eval(id, "bind", f) != fit {
            self.visited(id, f, true);
            let _ = self.rt.write_bind(id, f, v);
            self.fire(id, "onChange", f, fit, cx);
        }
    }
}

/// Whether an input method is composing in the field.
pub(super) fn marked<T: EntityInputHandler>(
    st: &Entity<T>,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    st.update(cx, |s, cx| s.marked_text_range(window, cx).is_some())
}

/// Whether an input method was composing in the field when Enter came. Enter then only
/// commits what was composed: it submits nothing.
pub(super) fn composing<T: EntityInputHandler>(
    st: &Entity<T>,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    st.update(cx, |s, cx| {
        let marked = s.marked_text_range(window, cx).is_some();
        if marked {
            s.unmark_text(window, cx);
        }
        marked
    })
}
