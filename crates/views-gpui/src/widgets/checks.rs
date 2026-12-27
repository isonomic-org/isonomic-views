// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `CheckboxGroup`: a checkbox per option, bound to the list of the ticked values. A press
//! adds the option's value to the list or takes it out; the list keeps the order of the
//! options. A bound value that is not a list ticks nothing.

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled, TestSupportExt,
    component::{Disableable, checkbox::Checkbox, v_flex},
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use super::{options, same_choice};
use crate::ViewPane;

/// The values of `values` that `chosen` holds after option `ix` was pressed: in the order of
/// the options, with `ix` added when it was not there and taken out when it was.
pub(crate) fn toggled(values: &[Value], chosen: &Value, ix: usize) -> Value {
    let held = |v: &Value| {
        chosen
            .as_list()
            .is_some_and(|l| l.iter().any(|c| same_choice(c, v)))
    };
    let out = values
        .iter()
        .enumerate()
        .filter(|(i, v)| if *i == ix { !held(v) } else { held(v) })
        .map(|(_, v)| v.clone())
        .collect::<Vec<_>>();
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
            let mut b = Checkbox::new(self.eid_as(&format!("check-{i}"), id, frame))
                .checked(ticked(v))
                .label(label)
                .disabled(disabled)
                .on_click(cx.listener(move |this, _: &bool, _, cx| {
                    let (_, values) = options(&this.rt.eval(id, "options", &f));
                    let next = toggled(&values, &this.rt.eval(id, "bind", &f), i);
                    if this.rt.write_bind(id, &f, next.clone()).is_ok() {
                        this.fire(id, "onChange", &f, next, cx);
                    }
                    cx.notify();
                }));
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

    #[test]
    fn a_press_adds_or_takes_out_in_the_order_of_the_options() {
        let opts: Vec<Value> = ["a", "b", "c"].map(|s| Value::Str(s.into())).to_vec();
        let none = Value::list(vec![]);
        assert_eq!(texts(&toggled(&opts, &none, 1)), ["b"]);
        let some = Value::list(vec![Value::Str("c".into()), Value::Str("a".into())]);
        assert_eq!(texts(&toggled(&opts, &some, 1)), ["a", "b", "c"]);
        assert_eq!(texts(&toggled(&opts, &some, 2)), ["a"]);
        // A value that is not a list ticks nothing: a press starts a list.
        assert_eq!(texts(&toggled(&opts, &Value::Bool(true), 0)), ["a"]);
    }
}
