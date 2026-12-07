// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `ColorPicker`: one palette color from a row of swatches. The bound value is the name of
//! the color, never a raw color.

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled, TestSupportExt,
    base::ColorSwatch, component::h_flex, div,
};
use views_catalog::{PALETTE, PICKER_COLORS};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, style};

/// The palette names a `colors` prop offers, in its order, each once. A name outside the
/// palette is left out; no list offers the default colors.
pub(crate) fn offered(v: &Value) -> Vec<&'static str> {
    let Some(list) = v.as_list() else {
        return PICKER_COLORS.to_vec();
    };
    let mut out: Vec<&'static str> = Vec::new();
    for item in list {
        let name = item.to_text();
        if let Some(p) = PALETTE.iter().find(|p| **p == name.trim())
            && !out.contains(p)
        {
            out.push(p);
        }
    }
    out
}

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
        let names = offered(&self.rt.eval(id, "colors", frame));
        let cur = self.rt.eval(id, "bind", frame).to_text();
        let picked = names.iter().copied().find(|n| *n == cur.trim());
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
            .border_2()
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
        h_flex()
            .id(self.eid_as("colors", id, frame))
            .test_support()
            .flex_wrap()
            .gap_2()
            .children(swatches.collect::<Vec<_>>())
            .into_any_element()
    }

    /// The element that holds the swatch of the palette color `name` in the picker `id`.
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
    fn a_list_offers_its_palette_names_once_in_order() {
        let list = Value::list(vec![
            Value::str("red"),
            Value::str("#ff0000"),
            Value::str(" blue "),
            Value::str("red"),
            Value::str("chart-2"),
        ]);
        assert_eq!(offered(&list), ["red", "blue", "chart-2"]);
        assert_eq!(offered(&Value::Null), PICKER_COLORS);
        assert!(offered(&Value::list(vec![])).is_empty());
    }

    #[test]
    fn names_read_as_words() {
        assert_eq!(color_label("blue"), "Blue");
        assert_eq!(color_label("chart-2"), "Chart 2");
        assert_eq!(color_label(""), "");
    }
}
