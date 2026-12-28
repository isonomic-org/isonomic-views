// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `CheckboxGroup`: a checkbox per option, bound to the list of the ticked values. A press
//! adds the option's value to the list or takes it out; the list keeps the order of the
//! options. A bound value that is not a list ticks nothing.

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt,
    component::{Disableable, checkbox::Checkbox, v_flex},
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use super::{options, same_choice};
use crate::ViewPane;

/// The list `chosen` holds after the option with value `pressed` was pressed: the value taken
/// out when it was there (with every option written alike) and put in when it was not. The
/// options' values come in the order of the options, once each; bound values that are no
/// option (filtered out, renamed or put there by the host) stay, after them.
pub(crate) fn toggled(values: &[Value], chosen: &Value, pressed: &Value) -> Value {
    let cur = chosen.as_list().unwrap_or(&[]);
    let on = !cur.iter().any(|c| same_choice(c, pressed));
    let held = |v: &Value| {
        if same_choice(v, pressed) {
            on
        } else {
            cur.iter().any(|c| same_choice(c, v))
        }
    };
    let mut out: Vec<Value> = vec![];
    for v in values {
        if held(v) && !out.iter().any(|o| same_choice(o, v)) {
            out.push(v.clone());
        }
    }
    if on && !values.iter().any(|v| same_choice(v, pressed)) {
        out.push(pressed.clone());
    }
    let option = |c: &Value| values.iter().any(|v| same_choice(c, v)) || same_choice(c, pressed);
    out.extend(cur.iter().filter(|c| !option(c)).cloned());
    Value::list(out)
}

impl ViewPane {
    pub(super) fn check_group_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let list = self.rt.eval(id, "options", frame);
        let (labels, values) = options(&list);
        let cur = self.rt.eval(id, "bind", frame);
        let ticked = |v: &Value| {
            cur.as_list()
                .is_some_and(|l| l.iter().any(|c| same_choice(c, v)))
        };
        let shown: Vec<&str> = labels
            .iter()
            .zip(&values)
            .filter(|(_, v)| ticked(v))
            .map(|(l, _)| l.as_str())
            .collect();
        self.note(id, frame, &shown.join(", "));
        let disabled = self.flag(id, "disabled", frame);
        let read_only = self.read_only_note(id, frame);
        let muted = crate::style::tokens(cx).muted_foreground;
        let mut col = v_flex().gap_2();
        for (i, (label, v)) in labels.into_iter().zip(&values).enumerate() {
            let help = list
                .as_list()
                .and_then(|l| l.get(i))
                .filter(|o| matches!(o, Value::Map(_)))
                .map(|o| o.field("description").to_text())
                .filter(|t| !t.is_empty());
            let f = frame.clone();
            let pressed = v.clone();
            let mut b = Checkbox::new(self.eid_as(&format!("check-{i}"), id, frame))
                .checked(ticked(v))
                .label(label)
                .disabled(disabled)
                .on_click(cx.listener(move |this, _: &bool, _, cx| {
                    let (_, values) = options(&this.rt.eval(id, "options", &f));
                    let next = toggled(&values, &this.rt.eval(id, "bind", &f), &pressed);
                    if this.rt.write_bind(id, &f, next.clone()).is_ok() {
                        this.fire(id, "onChange", &f, next, cx);
                    }
                    cx.notify();
                }));
            if let Some(d) = read_only {
                b = b.aria_description(d);
            }
            if let Some(h) = help {
                b = b.child(
                    div()
                        .id(ui::ElementId::Name("help".into()))
                        .test_support()
                        .text_sm()
                        .text_color(muted)
                        .child(h),
                );
            }
            col = col.child(b);
        }
        self.named_group(id, frame, col.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(v: &Value) -> Vec<String> {
        v.as_list().unwrap().iter().map(Value::to_text).collect()
    }

    fn strs(s: &[&str]) -> Vec<Value> {
        s.iter().map(|s| Value::Str((*s).into())).collect()
    }

    #[test]
    fn a_press_adds_or_takes_out_in_the_order_of_the_options() {
        let opts = strs(&["a", "b", "c"]);
        let none = Value::list(vec![]);
        let b = Value::Str("b".into());
        assert_eq!(texts(&toggled(&opts, &none, &b)), ["b"]);
        let some = Value::list(strs(&["c", "a"]));
        assert_eq!(texts(&toggled(&opts, &some, &b)), ["a", "b", "c"]);
        assert_eq!(texts(&toggled(&opts, &some, &opts[2])), ["a"]);
        // A value that is not a list ticks nothing: a press starts a list.
        assert_eq!(texts(&toggled(&opts, &Value::Bool(true), &opts[0])), ["a"]);
    }

    #[test]
    fn bound_values_that_are_no_option_are_kept() {
        let opts = strs(&["a", "b"]);
        let chosen = Value::list(strs(&["x", "a"]));
        assert_eq!(texts(&toggled(&opts, &chosen, &opts[1])), ["a", "b", "x"]);
        assert_eq!(texts(&toggled(&opts, &chosen, &opts[0])), ["x"]);
    }

    #[test]
    fn options_with_one_value_tick_and_untick_together() {
        let opts = strs(&["a", "a"]);
        let held = Value::list(strs(&["a"]));
        assert_eq!(
            texts(&toggled(&opts, &held, &opts[0])),
            Vec::<String>::new()
        );
        assert_eq!(
            texts(&toggled(&opts, &held, &opts[1])),
            Vec::<String>::new()
        );
        assert_eq!(
            texts(&toggled(&opts, &Value::list(vec![]), &opts[1])),
            ["a"]
        );
        // The number 1 and the text "1" are one value.
        let mixed = vec![Value::Num(1.0), Value::Str("1".into())];
        let one = Value::list(vec![Value::Num(1.0)]);
        assert!(texts(&toggled(&mixed, &one, &mixed[1])).is_empty());
    }

    #[test]
    fn a_press_on_an_option_that_went_away_still_counts() {
        let now = strs(&["b"]);
        let a = Value::Str("a".into());
        let held = Value::list(strs(&["a", "b"]));
        assert_eq!(texts(&toggled(&now, &held, &a)), ["b"]);
        assert_eq!(texts(&toggled(&now, &Value::list(vec![]), &a)), ["a"]);
    }
}
