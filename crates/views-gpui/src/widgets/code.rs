// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `CodeInput`: a one-time code of digits, one per box. The bound value is the text of the
//! digits typed; `onComplete` runs when the last one is typed.

use ui::{
    AnyElement, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Styled, TestSupportExt, Window,
    component::{
        Disableable, h_flex,
        input::{OtpEvent, OtpInput, OtpState},
    },
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::{Frame, code_digits, code_length};

use crate::{
    ViewPane,
    pane::{Held, Slot},
};

/// What a code shows in the report and in tests: its digits, or one mark for each when it
/// is masked.
pub(super) fn shown(digits: &str, masked: bool) -> String {
    if masked {
        "•".repeat(digits.chars().count())
    } else {
        digits.to_string()
    }
}

impl ViewPane {
    pub(super) fn code_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        let length = code_length(&self.rt.eval(id, "length", frame));
        let digits = code_digits(&self.rt.eval(id, "bind", frame), length);
        let masked = self.flag(id, "masked", frame);
        self.note(id, frame, &shown(&digits, masked));
        // A new length needs new boxes.
        let fresh = matches!(
            self.held.get(&key),
            Some(Held { slot: Slot::Code(_, n, _), .. }) if *n == length
        );
        if !fresh {
            let start = digits.clone();
            let state = cx.new(|cx| OtpState::new(length, window, cx).default_value(start));
            let (f, k) = (frame.clone(), key.clone());
            let sub = cx.subscribe_in(&state, window, move |this, st, ev: &OtpEvent, _, cx| {
                let typed = st.read(cx).value().to_string();
                let v = Value::str(typed.clone());
                match ev {
                    OtpEvent::Change if this.rt.eval(id, "bind", &f) != v => {
                        if let Some(Held {
                            slot: Slot::Code(_, _, seen),
                            ..
                        }) = this.held.get_mut(&k)
                        {
                            *seen = typed;
                        }
                        let _ = this.rt.write_bind(id, &f, v.clone());
                        this.fire(id, "onChange", &f, v, cx);
                        cx.notify();
                    }
                    OtpEvent::Complete => this.fire(id, "onComplete", &f, v, cx),
                    _ => {}
                }
            });
            self.held.insert(
                key.clone(),
                Held {
                    slot: Slot::Code(state, length, digits.clone()),
                    _subs: vec![sub],
                },
            );
        }
        let Some(Held {
            slot: Slot::Code(state, _, seen),
            ..
        }) = self.held.get_mut(&key)
        else {
            return div().into_any_element();
        };
        let state: Entity<OtpState> = state.clone();
        // The boxes take the bound value only when it changed: a frame drawn before the
        // boxes have told what was typed must not put back the value from before.
        if *seen != digits {
            *seen = digits.clone();
            if state.read(cx).value().as_ref() != digits {
                state.update(cx, |s, cx| s.set_value(digits, window, cx));
            }
        }
        if state.read(cx).is_masked() != masked {
            state.update(cx, |s, cx| s.set_masked(masked, window, cx));
        }
        let groups = self
            .num(id, "groups", frame)
            .filter(|n| n.is_finite() && *n >= 1.0)
            .map_or(2, |n| (n as usize).min(length));
        let disabled = self.flag(id, "disabled", frame);
        // A row, so that the boxes keep their own width and start at the left. The boxes
        // take typed digits, so over them the pointer is the text cursor, as over any text
        // field; a disabled code keeps the arrow.
        let row = if disabled {
            h_flex()
        } else {
            h_flex().cursor_text()
        };
        row.id(self.eid_as("code", id, frame))
            .test_support()
            .child({
                let mut e = OtpInput::new(&state).groups(groups).disabled(disabled);
                if let Some(name) = self.name(id, frame) {
                    e = e.accessibility_label(name);
                }
                e
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::shown;

    #[test]
    fn a_masked_code_shows_one_mark_a_digit() {
        assert_eq!(shown("0429", false), "0429");
        assert_eq!(shown("0429", true), "••••");
        assert_eq!(shown("", true), "");
    }
}
