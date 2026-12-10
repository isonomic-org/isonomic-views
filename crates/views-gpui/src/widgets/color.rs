// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `ColorPicker`: one palette color from a row of swatches. The bound value is the name of
//! the color, never a raw color.

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, base::ColorSwatch, component::h_flex, div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::{Frame, offered_colors, picked_color};

use crate::{ViewPane, style};

/// A palette name as a reader reads it: "chart-2" is "Chart 2".
pub(crate) fn color_label(name: &str) -> String {
    let words = name.replace('-', " ");
    let mut chars = words.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

impl ViewPane {
    pub(super) fn color_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = self.rt.eval(id, "colors", frame);
        let names = offered_colors(&colors);
        let picked = picked_color(&self.rt.eval(id, "bind", frame), &colors);
        self.note(id, frame, picked.unwrap_or_default());
        let disabled = self.flag(id, "disabled", frame);
        let t = style::tokens(cx);
        let pane = cx.entity().downgrade();
        let swatches = names.into_iter().map(|name| {
            let selected = picked == Some(name);
            let f = frame.clone();
            let pane = pane.clone();
            let swatch = ColorSwatch::new(
                self.eid_as(&format!("cs{name}-"), id, frame),
                style::palette(&t, name),
            )
            .accessibility_label(color_label(name))
            .selected(selected)
            .disabled(disabled)
            .size(style::size(6))
            .rounded(style::round())
            .bg(style::palette(&t, name))
            .border(style::ring())
            .border_color(if selected { t.foreground } else { t.background })
            .on_click(move |_, _, _, cx| {
                let _ = pane.update(cx, |this, cx| this.pick_color(id, &f, name, cx));
            });
            div()
                .id(self.swatch_id(id, frame, name))
                .test_support()
                .rounded(style::round())
                .child(swatch)
        });
        let mut row = h_flex().id(self.eid_as("colors", id, frame));
        if let Some(name) = self.name(id, frame) {
            row = row.role(ui::Role::Group).aria_label(name);
        }
        row.test_support()
            .flex_wrap()
            .gap_2()
            .children(swatches.collect::<Vec<_>>())
            .into_any_element()
    }

    /// The element that holds the swatch of the palette color `name` in the picker `id`.
    #[doc(hidden)]
    pub fn swatch_id(&self, id: NodeId, frame: &Frame, name: &str) -> ui::ElementId {
        self.eid_as(&format!("color-{name}-"), id, frame)
    }

    /// The reader picked the palette color `name` in the color picker `id`.
    pub(crate) fn pick_color(&mut self, id: NodeId, f: &Frame, name: &str, cx: &mut Context<Self>) {
        let v = Value::str(name);
        if self.flag(id, "disabled", f) || self.rt.eval(id, "bind", f) == v {
            return;
        }
        let _ = self.rt.write_bind(id, f, v.clone());
        self.fire(id, "onChange", f, v, cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_read_as_words() {
        assert_eq!(color_label("blue"), "Blue");
        assert_eq!(color_label("chart-2"), "Chart 2");
        assert_eq!(color_label(""), "");
    }
}
