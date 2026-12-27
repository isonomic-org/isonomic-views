// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The badge: a small label on one line in a tone, filled or outlined, with a leading icon or
//! a dot in the tone, and, with `onRemove`, a close button that makes it a removable tag.
//! Its text is its name; only the close button takes a press.

use ui::{
    AnyElement, Context, IntoElement, ParentElement, Styled,
    component::{
        Icon, Sizable,
        button::{Button, ButtonVariants},
    },
    div,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, display::tone_tag, style};

impl ViewPane {
    pub(crate) fn badge(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let tone = self.tone_word(id, "tone", frame);
        let (t, label) = self.label_text(id, frame, cx);
        self.note(id, frame, &t);
        let mut tag = tone_tag(tone.as_deref());
        if self.s(id, "variant", frame).as_deref() == Some("outline") {
            tag = tag.outline();
        }
        let removable = self.rt.has(id, "onRemove");
        // A removable tag is a size up, so its close button fits inside it, as in a tag field.
        if !removable {
            tag = tag.small();
        }
        let ink = style::tone(&theme, tone.as_deref().unwrap_or("muted"));
        if self.flag(id, "dot", frame) {
            tag = tag.child(
                div()
                    .flex_none()
                    .size(style::step(2))
                    .rounded_full()
                    .bg(ink),
            );
        } else if let Some(icon) = self.s(id, "icon", frame).and_then(|n| style::icon(&n)) {
            tag = tag.child(Icon::new(icon).size_3());
        }
        // In a row narrower than its text the badge shrinks, keeps to one line and ends in an
        // ellipsis; its name stays the whole text.
        let text = div().min_w_0().truncate();
        let text = match label {
            Some(styled) => text.child(styled),
            None => text.child(t.clone()),
        };
        tag = tag.flex_shrink(1.).min_w_0().overflow_hidden().child(text);
        if removable {
            let f = frame.clone();
            tag = tag.child(
                Button::new(self.eid_as("remove", id, frame))
                    .ghost()
                    .xsmall()
                    .icon(style::remove_icon())
                    .accessibility_label(format!("Remove {t}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let text = this.rt.text(id, &f);
                        this.fire(id, "onRemove", &f, views_expr::Value::str(text), cx);
                    })),
            );
        }
        tag.into_any_element()
    }
}
