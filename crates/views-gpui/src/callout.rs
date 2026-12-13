// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The callout: an icon beside a bold title line and one paragraph of text. The title and the
//! text are selectable, and the text is drawn as `Text` draws it, inline tags and links
//! included. Drawn in the tone's colours, as the library draws its own alerts.

use ui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, TestSupportExt,
    component::{Icon, h_flex, v_flex},
    div,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, style};

impl ViewPane {
    pub(crate) fn callout(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let tone = self.tone_word(id, "tone", frame);
        let tone = tone.as_deref().unwrap_or("neutral");
        let (fg, bg, rule) = style::callout_colors(&theme, tone);
        let icon = self
            .s(id, "icon", frame)
            .and_then(|n| style::icon(&n))
            .unwrap_or_else(|| style::callout_icon(tone));
        let (text, body) = self.inline(id, frame, cx);
        self.note(id, frame, &text);
        let mut content = v_flex().flex_1().min_w_0().overflow_hidden().gap_1();
        if let Some(title) = self.s(id, "title", frame) {
            // Slot 1: the text takes slot 0, as it does in `Text`.
            let title = self.text_el(id, frame, 1, title, cx);
            content = content.child(
                div()
                    .w_full()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            );
        }
        h_flex()
            .id(self.eid(id, frame))
            .test_support()
            .role(Role::Note)
            .w_full()
            .items_start()
            .gap_3()
            .px_4()
            .py_2p5()
            .text_sm()
            .text_color(fg)
            .bg(bg)
            .border_1()
            .border_color(rule)
            .rounded(theme.radius)
            .child(div().mt_0p5().child(Icon::new(icon).text_color(fg)))
            .child(content.child(body))
            .into_any_element()
    }
}
