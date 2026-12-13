// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `<Icon>`: a catalog icon in a palette color or a tone. Its `label` is the name assistive
//! technology reads for it and is never drawn; an icon without one is decorative and is left
//! out of the accessibility tree. A name an expression gives that is not a catalog icon draws
//! the fallback and is a `bad-value` warning on the node.

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, TestSupportExt, base::TestTextExt, component::Icon, div,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, style};

impl ViewPane {
    pub(crate) fn icon_el(&self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) -> AnyElement {
        let theme = style::tokens(cx);
        let name = self
            .rt
            .checked_text(id, "name", frame, |n| {
                style::icon(n).is_none().then(|| {
                    (
                        format!("'{n}' is not a known icon; a square is drawn"),
                        views_catalog::icon_hint(n),
                    )
                })
            })
            .and_then(|n| style::icon(&n))
            .unwrap_or_else(style::fallback_icon);
        let color = self
            .palette_word(id, "color", frame)
            .map(|c| style::palette(&theme, &c))
            .or(self
                .tone_word(id, "tone", frame)
                .map(|t| style::tone(&theme, &t)))
            .unwrap_or(theme.foreground);
        let icon = Icon::new(name).text_color(color);
        let icon = match self.s(id, "size", frame).as_deref() {
            Some("sm") => icon.size_3p5(),
            Some("lg") => icon.size_7(),
            _ => icon.size_4(),
        };
        let Some(label) = self.name(id, frame) else {
            return icon.into_any_element();
        };
        let label = label.trim().to_string();
        div()
            .flex_none()
            .id(self.eid_as("icon", id, frame))
            .test_support()
            .role(Role::Image)
            .aria_label(label.clone())
            .child(icon)
            .test_alt_text(label)
            .into_any_element()
    }
}
