// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The callout: an icon beside a bold title line and its body. A body of text and inline
//! tags is one paragraph, drawn as `Text` draws it, links included; a body with blocks
//! stacks them, and the buttons right inside it stand in a row of actions at the end. The
//! title and the text are selectable. With `bind` it has a close button that sets the
//! value to false and hides it. Drawn in the tone's colours, as the library draws its own
//! alerts.

use ui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{
        Icon, Sizable,
        button::{Button, ButtonVariants},
        h_flex, v_flex,
    },
    div,
};
use views_expr::Value;
use views_ir::{Kind, NodeId};
use views_runtime::{Frame, INLINE_TAGS};

use crate::{ViewPane, style};

impl ViewPane {
    pub(crate) fn callout(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let dismissible = self.rt.has(id, "bind");
        // Dismissed: nothing is drawn until the value is true again.
        if dismissible && !self.rt.eval(id, "bind", frame).truthy() {
            return div().into_any_element();
        }
        let theme = style::tokens(cx);
        let tone = self.tone_word(id, "tone", frame);
        let tone = tone.as_deref().unwrap_or("neutral");
        let (fg, bg, rule) = style::callout_colors(&theme, tone);
        let icon = self
            .s(id, "icon", frame)
            .and_then(|n| style::icon(&n))
            .unwrap_or_else(|| style::callout_icon(tone));
        let kids = (self.rt.doc().node(id))
            .map(|n| n.children.clone())
            .unwrap_or_default();
        let inline = kids.iter().all(|k| {
            (self.rt.doc().node(*k))
                .is_none_or(|k| k.kind != Kind::Element || INLINE_TAGS.contains(&k.tag.as_str()))
        });
        let mut content = v_flex().flex_1().min_w_0().overflow_hidden().gap_1();
        if let Some(title) = self.s(id, "title", frame) {
            // Slot 1: the text takes slot 0, as it does in `Text`.
            let title = self.text_el(id, frame, 1, title.clone(), cx);
            content = content.child(
                div()
                    .w_full()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            );
        }
        if inline {
            let (text, body) = self.inline(id, frame, cx);
            self.note(id, frame, &text);
            content = content.child(body);
        } else {
            let title = self.s(id, "title", frame).unwrap_or_default();
            self.note(id, frame, &title);
            let mut drawn = Vec::new();
            self.children_into(&kids, frame, window, cx, &mut drawn);
            let (actions, blocks): (Vec<_>, Vec<_>) = drawn
                .into_iter()
                .partition(|(k, _)| self.rt.doc().node(*k).is_some_and(|k| k.is("Button")));
            content = content.child(
                v_flex()
                    .w_full()
                    .gap_2()
                    .children(blocks.into_iter().map(|(_, e)| e)),
            );
            if !actions.is_empty() {
                content = content.child(
                    h_flex()
                        .pt_1()
                        .gap_2()
                        .flex_wrap()
                        .children(actions.into_iter().map(|(_, e)| e)),
                );
            }
        }
        // A danger callout is an alert, so one that appears is announced.
        let role = if tone == "danger" {
            Role::Alert
        } else {
            Role::Note
        };
        let mut e = h_flex()
            .id(self.eid(id, frame))
            .test_support()
            .role(role)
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
            .child(content);
        if dismissible {
            let f = frame.clone();
            e = e.child(
                Button::new(self.eid_as("dismiss", id, frame))
                    .ghost()
                    .xsmall()
                    .icon(style::remove_icon())
                    .accessibility_label(crate::reader::word("dismiss"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let _ = this.rt.write_bind(id, &f, Value::Bool(false));
                        this.fire(id, "onDismiss", &f, Value::Null, cx);
                        cx.notify();
                    })),
            );
        }
        e.into_any_element()
    }
}
