// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Toggle`, a button that stays pressed, and `ToggleGroup`, a row of them holding one value
//! or a list of values. Both are the library's; the pressed state comes from the bound value
//! on every frame and a press writes it back.

use ui::{
    AnyElement, Context, IntoElement, Styled,
    component::{
        Disableable, Sizable,
        button::{Toggle, ToggleGroup, ToggleVariants},
    },
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{
    ViewPane, style,
    widgets::{options, same_choice},
};

/// Size and look shared by a toggle and a group.
fn looks<T: Sizable + ToggleVariants>(t: T, size: Option<&str>, variant: Option<&str>) -> T {
    let t = match size {
        Some("sm") => t.small(),
        Some("lg") => t.large(),
        _ => t,
    };
    match variant {
        Some("outline") => t.outline(),
        _ => t.ghost(),
    }
}

impl ViewPane {
    pub(crate) fn toggle_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let on = self.rt.eval(id, "bind", frame).truthy();
        let label = self.name(id, frame);
        self.note(
            id,
            frame,
            &format!("{}: {on}", label.clone().unwrap_or_default()),
        );
        let icon = self.s(id, "icon", frame).and_then(|n| style::icon(&n));
        let icon_only = icon.is_some() && (self.flag(id, "iconOnly", frame) || label.is_none());
        let mut t = Toggle::new(self.eid(id, frame)).checked(on);
        if let Some(icon) = icon {
            t = t.icon(icon);
        }
        if let Some(l) = label {
            t = if icon_only {
                t.accessibility_label(l.clone()).tooltip(l)
            } else {
                t.label(l)
            };
        }
        let t = looks(
            t,
            self.s(id, "size", frame).as_deref(),
            self.s(id, "variant", frame).as_deref(),
        );
        let f = frame.clone();
        t.disabled(self.flag(id, "disabled", frame))
            .on_click(cx.listener(move |this, v: &bool, _, cx| {
                if this.flag(id, "disabled", &f) {
                    return;
                }
                let _ = this.rt.write_bind(id, &f, Value::Bool(*v));
                this.fire(id, "onChange", &f, Value::Bool(*v), cx);
            }))
            .into_any_element()
    }

    pub(crate) fn toggle_group_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let opts = self.rt.eval(id, "options", frame);
        let (labels, values) = options(&opts);
        let multiple = self.flag(id, "multiple", frame);
        let pressed = pressed_of(&self.rt.eval(id, "bind", frame), &values, multiple);
        let shown: Vec<String> = labels
            .iter()
            .zip(&pressed)
            .filter(|(_, p)| **p)
            .map(|(l, _)| l.clone())
            .collect();
        self.note(id, frame, &shown.join(", "));
        let items = opts.as_list().unwrap_or(&[]).to_vec();
        let toggles = labels.into_iter().enumerate().map(|(ix, l)| {
            let item = items.get(ix).cloned().unwrap_or(Value::Null);
            let icon = match &item {
                Value::Map(_) => style::icon(&item.field("icon").to_text()),
                _ => None,
            };
            let mut t = Toggle::new(self.eid_as(&format!("tg{ix}-"), id, frame))
                .checked(pressed.get(ix).copied().unwrap_or(false));
            if let Some(icon) = icon {
                t = t.icon(icon);
            }
            if icon.is_some() && item.field("iconOnly").truthy() {
                t.accessibility_label(l.clone()).tooltip(l)
            } else {
                t.label(l)
            }
        });
        let mut g = ToggleGroup::new(self.eid(id, frame)).children(toggles);
        if !multiple {
            g = g.single();
        }
        if let Some(name) = self.name(id, frame) {
            g = g.accessibility_label(name);
        }
        let g = looks(
            g,
            self.s(id, "size", frame).as_deref(),
            self.s(id, "variant", frame).as_deref(),
        );
        let f = frame.clone();
        let g = g
            .flex_wrap()
            .disabled(self.flag(id, "disabled", frame))
            .on_click(
                cx.listener(move |this, next: &Vec<bool>, _, cx| this.toggled(id, &f, next, cx)),
            );
        g.into_any_element()
    }

    /// The reader pressed a toggle of a group; `next` is what each would be after the press.
    fn toggled(&mut self, id: NodeId, frame: &Frame, next: &[bool], cx: &mut Context<Self>) {
        if self.flag(id, "disabled", frame) {
            return;
        }
        let (_, values) = options(&self.rt.eval(id, "options", frame));
        let chosen: Vec<Value> = values
            .iter()
            .zip(next)
            .filter(|(_, on)| **on)
            .map(|(v, _)| v.clone())
            .collect();
        // A required group keeps its last pressed toggle.
        if chosen.is_empty() && self.flag(id, "required", frame) {
            return;
        }
        let v = if self.flag(id, "multiple", frame) {
            Value::list(chosen)
        } else {
            chosen.into_iter().next().unwrap_or(Value::Null)
        };
        let _ = self.rt.write_bind(id, frame, v.clone());
        self.fire(id, "onChange", frame, v, cx);
    }
}

/// Which options the bound value presses: the one it equals, or with `multiple` each one in
/// the list. A value that is none of the options presses none.
pub(crate) fn pressed_of(bound: &Value, values: &[Value], multiple: bool) -> Vec<bool> {
    values
        .iter()
        .map(|v| {
            if multiple {
                bound
                    .as_list()
                    .is_some_and(|l| l.iter().any(|b| same_choice(v, b)))
            } else {
                same_choice(v, bound)
            }
        })
        .collect()
}
