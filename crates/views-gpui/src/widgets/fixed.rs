// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A dropdown or picker with `readOnly`: a box shaped like the field that holds what the
//! control would show, as text the reader can select and copy. It takes the keyboard focus
//! in Tab order, never opens and changes nothing.

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, TestSupportExt, component::h_flex, div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::{Frame, format_time, parse_time};

use super::{choice, date};
use crate::{ViewPane, style};

/// The pickers drawn as [`ViewPane::read_only_el`] while `readOnly` holds.
pub(crate) const FIXED_TAGS: &[&str] = &["Select", "Combobox", "DatePicker", "TimePicker"];

impl ViewPane {
    /// What the picker `tag` of node `id` shows for its bound value, as text.
    fn fixed_text(&self, id: NodeId, frame: &Frame, tag: &str) -> String {
        let cur = self.rt.eval(id, "bind", frame);
        match tag {
            "Select" | "Combobox" => {
                let (labels, values) = choice::options(&self.rt.eval(id, "options", frame));
                let label = |v: &Value| {
                    values
                        .iter()
                        .position(|o| choice::same_choice(o, v))
                        .and_then(|i| labels.get(i).cloned())
                };
                match (self.flag(id, "multiple", frame), cur.as_list()) {
                    (true, Some(chosen)) => chosen
                        .iter()
                        .filter_map(label)
                        .collect::<Vec<_>>()
                        .join(", "),
                    (true, None) => String::new(),
                    (false, _) => label(&cur).unwrap_or_default(),
                }
            }
            "DatePicker" => {
                let range = self.flag(id, "range", frame);
                date::shown(&cur, range, !range && self.flag(id, "time", frame))
            }
            "TimePicker" => cur
                .as_str()
                .and_then(parse_time)
                .map(format_time)
                .unwrap_or_default(),
            _ => cur.to_text(),
        }
    }

    /// The read-only form of the picker `tag`.
    pub(super) fn read_only_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        tag: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let text = self.fixed_text(id, frame, tag);
        self.note(id, frame, &text);
        let theme = style::tokens(cx);
        let focus = self.stop_focus(self.key(id, frame), cx);
        let shown = match text.is_empty() {
            true => div()
                .text_color(theme.muted_foreground)
                .child(self.s(id, "placeholder", frame).unwrap_or_default())
                .into_any_element(),
            false => self.text_el(id, frame, 0, text, cx),
        };
        let role = match tag {
            "DatePicker" | "TimePicker" => Role::TextInput,
            _ => Role::ComboBox,
        };
        let mut e = h_flex()
            .id(self.eid(id, frame))
            .test_support()
            .role(role)
            .track_focus(&focus)
            .w_full()
            .h_8()
            .px_3()
            .items_center()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_sm()
            .child(div().min_w_0().truncate().child(shown));
        if let Some(name) = self.name(id, frame) {
            e = e.aria_label(name);
        }
        e.into_any_element()
    }
}
