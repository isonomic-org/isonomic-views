// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `TagInput`: a list of short texts the reader types. Enter, a comma or leaving the field
//! adds what is typed as a tag (a pasted "a, b, c" adds three); each tag has a button that
//! removes it, and Backspace in the empty field removes the last. The bound value is the list
//! of tags.

use ui::{
    AnyElement, AppContext, Context, Entity, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Styled, TestSupportExt, Window,
    component::{
        Sizable,
        button::{Button, ButtonVariants},
        h_flex,
        input::{Input, InputEvent, InputState},
        tag::Tag,
        v_flex,
    },
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{
    ViewPane,
    pane::{Held, Slot},
    style,
};

/// The tags a bound value holds: the items of a list, as text.
pub(super) fn held(cur: &Value) -> Vec<String> {
    cur.as_list()
        .unwrap_or(&[])
        .iter()
        .map(Value::to_text)
        .collect()
}

/// The most tags a list takes: `max` in whole tags, the part of a tag dropped (2.5 is 2).
/// No number, a negative one or one that is not finite is no limit.
fn most(max: Option<f64>) -> usize {
    match max {
        Some(n) if n.is_finite() && n >= 0.0 => n as usize,
        _ => usize::MAX,
    }
}

/// `tags` with each of `typed` added: trimmed, not empty, not there already, and no more
/// than `most` in all.
fn with(mut tags: Vec<Value>, typed: &[&str], most: usize) -> Vec<Value> {
    for t in typed.iter().map(|t| t.trim()).filter(|t| !t.is_empty()) {
        if tags.len() >= most {
            break;
        }
        if !tags.iter().any(|v| v.to_text() == t) {
            tags.push(Value::str(t));
        }
    }
    tags
}

impl ViewPane {
    pub(super) fn tags_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        let tags = held(&self.rt.eval(id, "bind", frame));
        self.note(id, frame, &tags.join(", "));
        if !self.held.contains_key(&key) {
            let placeholder = self.s(id, "placeholder", frame).unwrap_or_default();
            let state = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
            let f = frame.clone();
            let sub = cx.subscribe_in(
                &state,
                window,
                move |this, st, ev: &InputEvent, window, cx| {
                    let text = st.read(cx).value().to_string();
                    match ev {
                        // A comma ends a tag; what follows the last one is still being typed.
                        InputEvent::Change if text.contains(',') => {
                            let (done, rest) = text.rsplit_once(',').unwrap_or(("", &text));
                            this.add_tags(id, &f, &done.split(',').collect::<Vec<_>>(), cx);
                            let rest = rest.trim_start().to_string();
                            st.update(cx, |s, cx| s.set_value(rest, window, cx));
                        }
                        InputEvent::PressEnter { .. } if super::text::composing(st, window, cx) => {
                        }
                        InputEvent::PressEnter { .. } if text.trim().is_empty() => {
                            // Nothing typed: Enter is for the form around the field.
                            if !this.flag(id, "disabled", &f) {
                                this.submit_form(id, &f, cx);
                            }
                        }
                        InputEvent::PressEnter { .. } | InputEvent::Blur
                            if !text.trim().is_empty() =>
                        {
                            this.add_tags(id, &f, &[text.as_str()], cx);
                            st.update(cx, |s, cx| s.set_value("", window, cx));
                        }
                        _ => {}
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
        let state: Entity<InputState> = state.clone();
        let disabled = self.flag(id, "disabled", frame);
        let contained = self.contained();
        let full = tags.len() >= most(self.num(id, "max", frame));
        self.menu_inside(&state, cx);
        let mut field = Input::new(&state)
            .disabled(disabled || full)
            .invalid(self.invalid(id, frame));
        if let Some(name) = self.name(id, frame) {
            field = field.accessibility_label(name);
        }
        if tags.is_empty() {
            return field.into_any_element();
        }
        let chips = tags.into_iter().enumerate().map(|(i, t)| {
            let f = frame.clone();
            let gone = t.clone();
            let chip = Tag::secondary().child(t);
            if disabled {
                return chip;
            }
            let remove = Button::new(ui::ElementId::from(i))
                .ghost()
                .xsmall()
                .icon(style::remove_icon());
            // A contained pane draws no popup the window places.
            let remove = if contained {
                remove
            } else {
                remove.tooltip(format!("Remove {gone}"))
            };
            chip.child(remove.on_click(cx.listener(move |this, _, _, cx| {
                this.remove_tag(id, &f, i, &gone, cx);
            })))
        });
        v_flex()
            .gap_1p5()
            .child(
                h_flex()
                    .id(self.eid_as("tags", id, frame))
                    .test_support()
                    .flex_wrap()
                    .gap_1()
                    .children(chips.collect::<Vec<_>>()),
            )
            .child(field)
            // Backspace in the empty field takes the last tag out, before the field sees it.
            .capture_key_down(cx.listener({
                let f = frame.clone();
                move |this, ev: &KeyDownEvent, _, cx| {
                    let k = &ev.keystroke;
                    if k.key != "backspace"
                        || k.modifiers.modified()
                        || !state.read(cx).value().is_empty()
                    {
                        return;
                    }
                    let tags = held(&this.rt.eval(id, "bind", &f));
                    if let Some(last) = tags.last() {
                        this.remove_tag(id, &f, tags.len() - 1, last, cx);
                    }
                }
            }))
            .into_any_element()
    }

    /// Add what the reader typed to the list of the tag field `id`.
    fn add_tags(&mut self, id: NodeId, f: &Frame, typed: &[&str], cx: &mut Context<Self>) {
        if self.flag(id, "disabled", f) {
            return;
        }
        let cur = self.rt.eval(id, "bind", f);
        let before = cur.as_list().unwrap_or(&[]).to_vec();
        let after = with(before.clone(), typed, most(self.num(id, "max", f)));
        if after != before {
            let v = Value::list(after);
            let _ = self.rt.write_bind(id, f, v.clone());
            self.fire(id, "onChange", f, v, cx);
        }
        cx.notify();
    }

    /// Take the tag at place `at` out of the list of the tag field `id`, if it still reads
    /// `tag` there.
    pub(crate) fn remove_tag(
        &mut self,
        id: NodeId,
        f: &Frame,
        at: usize,
        tag: &str,
        cx: &mut Context<Self>,
    ) {
        let cur = self.rt.eval(id, "bind", f);
        let mut tags = cur.as_list().unwrap_or(&[]).to_vec();
        if self.flag(id, "disabled", f) || tags.get(at).map(Value::to_text).as_deref() != Some(tag)
        {
            return;
        }
        tags.remove(at);
        let v = Value::list(tags);
        let _ = self.rt.write_bind(id, f, v.clone());
        self.fire(id, "onChange", f, v, cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(v: &[Value]) -> Vec<String> {
        v.iter().map(Value::to_text).collect()
    }

    #[test]
    fn typed_tags_are_trimmed_and_not_added_twice() {
        let had = vec![Value::str("red")];
        let got = with(had, &[" blue ", "", "red", "blue", "  "], usize::MAX);
        assert_eq!(texts(&got), ["red", "blue"]);
    }

    #[test]
    fn a_full_list_takes_no_more() {
        let got = with(vec![Value::str("a")], &["b", "c"], 2);
        assert_eq!(texts(&got), ["a", "b"]);
        // A part of a tag is dropped; no number, or one below zero, is no limit.
        assert_eq!(most(Some(3.9)), 3);
        assert_eq!(most(Some(2.5)), 2);
        assert_eq!(most(Some(0.0)), 0);
        assert_eq!(most(Some(0.9)), 0);
        assert_eq!(most(Some(-0.5)), usize::MAX);
        assert_eq!(most(Some(f64::INFINITY)), usize::MAX);
        assert_eq!(most(Some(f64::NEG_INFINITY)), usize::MAX);
        assert_eq!(most(Some(f64::NAN)), usize::MAX);
        assert_eq!(most(Some(-1.0)), usize::MAX);
        assert_eq!(most(None), usize::MAX);
    }
}
