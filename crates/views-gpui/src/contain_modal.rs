// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The modal surfaces of a contained pane (see `contain.rs`): each open `Dialog` and the
//! question of a `confirm` action cover the pane, not the window, take the focus and keep it
//! (Tab goes round inside), and Escape closes them; notifications stack in the pane's corner.

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement,
    Role, StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{
        FocusTrapElement, Sizable,
        button::{Button, ButtonVariants},
        h_flex, v_flex,
    },
    div,
};
use views_runtime::Tone;

use crate::{ViewPane, style};

impl ViewPane {
    /// The open dialogs of a contained pane, oldest first, each over the pane with its content
    /// in a card, and above each the popups opened inside it.
    pub(crate) fn contained_dialogs(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let open: Vec<_> = self
            .dialogs
            .iter()
            .map(|d| (d.id, d.frame.clone()))
            .collect();
        let mut out = Vec::new();
        for (ix, (id, frame)) in open.into_iter().enumerate() {
            // Over the window, the window draws a Dialog; the pane draws the rest itself.
            let tag = self
                .rt
                .doc()
                .node(id)
                .map(|n| n.tag.clone())
                .unwrap_or_default();
            if !self.contained() && tag == "Dialog" {
                continue;
            }
            if tag == "Gallery" {
                out.extend(self.gallery_viewer(id, &frame, cx));
                continue;
            }
            let outer_seen = std::mem::take(&mut self.seen);
            let outer = (self.truncated, self.no_select, self.one_line);
            self.one_line = false;
            let outer_forms = std::mem::take(&mut self.forms);
            self.in_dialog = true;
            self.no_select = false;
            self.start_budget();
            let layer = self.take_layer();
            let kids: Vec<AnyElement> = self.kids(id, &frame, window, cx);
            let footer = self.dialog_footer(id, &frame, window, cx);
            let inside = std::mem::replace(self.contain_layer_mut(), layer);
            self.in_dialog = false;
            self.forms = outer_forms;
            (self.truncated, self.no_select, self.one_line) = outer;
            if let Some(d) = self.dialogs.get_mut(ix) {
                d.seen = std::mem::replace(&mut self.seen, outer_seen);
            }
            let t = style::tokens(cx);
            let dismissible =
                !self.rt.has(id, "dismissible") || self.flag(id, "dismissible", &frame);
            let width = match self.s(id, "size", &frame).as_deref() {
                Some("sm") => style::size(96),
                Some("lg") => style::size(160),
                _ => style::size(128),
            };
            let side = crate::sheet::side_of(&tag, self.s(id, "side", &frame).as_deref());
            let inst = frame.inst.clone();
            let focus = self.popup_focus(&(id, inst.clone()), cx);
            // Closing gives the focus back to what had it when the dialog opened.
            let close =
                move |this: &mut ViewPane, window: &mut Window, cx: &mut Context<ViewPane>| {
                    let back = crate::dialog::closed(this, id, &inst, cx);
                    cx.notify();
                    this.dialog_focus_back(back, window, cx);
                };
            let mut head = h_flex().w_full().justify_between().gap_2();
            head = head.child(
                div()
                    .text_lg()
                    .font_weight(ui::FontWeight::SEMIBOLD)
                    .children(self.s(id, "title", &frame).filter(|t| !t.is_empty())),
            );
            if dismissible {
                let close = close.clone();
                head = head.child(
                    Button::new(self.eid_as("dx", id, &frame))
                        .ghost()
                        .small()
                        .icon(style::remove_icon())
                        .on_click(cx.listener(move |this, _, window, cx| close(this, window, cx))),
                );
            }
            let card = crate::sheet::shaped(self.surface(cx), side, width, &t);
            let mut card = card
                .p_4()
                .max_w_full()
                .max_h_full()
                .flex()
                .flex_col()
                .gap_3()
                .child(head);
            if let Some(text) = self.s(id, "description", &frame).filter(|t| !t.is_empty()) {
                card = card.child(div().text_sm().text_color(t.muted_foreground).child(text));
            }
            // A dialog taller than the pane scrolls its body; the title stays.
            let body = self.dialog_content(ix, v_flex().w_full().gap_3().children(kids), cx);
            let card = card.child(
                div()
                    .id(self.eid_as("db", id, &frame))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(body),
            );
            // The footer stays below the content that scrolls.
            let card = card.children(footer);
            let mut scrim = div()
                .id(self.eid_as("ds", id, &frame))
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .bg(t.overlay)
                .occlude();
            scrim = crate::sheet::placed(scrim, side);
            let escape = close.clone();
            if dismissible {
                scrim = scrim.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| close(this, window, cx)),
                );
            }
            // The card itself is the dialog, so its height is held to the pane's.
            let card = card
                .id(self.eid_as("dc", id, &frame))
                .role(Role::Dialog)
                .track_focus(&focus)
                .focus_trap(self.eid_as("dt", id, &frame), &focus)
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, window, cx| {
                    if ev.keystroke.key == "escape" {
                        cx.stop_propagation();
                        if dismissible {
                            escape(this, window, cx);
                        }
                    }
                }));
            out.push(scrim.child(card).into_any_element());
            out.extend(inside.into_iter().flatten());
        }
        out
    }

    /// The question of a `confirm` action, over a contained pane.
    pub(crate) fn contained_ask(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let ask = self.contain.ask.clone()?;
        let t = style::tokens(cx);
        let (title, text) = if ask.title.is_empty() {
            (ask.text.clone(), String::new())
        } else {
            (ask.title.clone(), ask.text.clone())
        };
        let reply = |agree: bool| {
            move |this: &mut ViewPane,
                  _: &ui::ClickEvent,
                  window: &mut Window,
                  cx: &mut Context<ViewPane>| {
                this.contained_answer(agree, window, cx)
            }
        };
        let focus = self.ask_focus(cx);
        let cancel = self
            .contain
            .ask_cancel
            .get_or_insert_with(|| cx.focus_handle())
            .clone();
        let ok = Button::new("contained-ok").label(ask.ok.clone());
        let ok = match ask.tone {
            Tone::Danger => ok.danger(),
            Tone::Warning => ok.warning(),
            Tone::Success => ok.success(),
            // Deliberate fallback for a variant a later release may add.
            _ => ok.primary(),
        };
        let card = self
            .surface(cx)
            .rounded(t.radius_lg)
            .p_4()
            .w(style::size(96))
            .max_w_full()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_lg()
                    .font_weight(ui::FontWeight::SEMIBOLD)
                    .child(title),
            )
            .children(
                (!text.is_empty())
                    .then(|| div().text_sm().text_color(t.muted_foreground).child(text)),
            )
            .child(
                h_flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        Button::new("contained-cancel")
                            .track_focus(&cancel)
                            .outline()
                            .label(ask.cancel.clone())
                            .on_click(cx.listener(reply(false))),
                    )
                    .child(ok.on_click(cx.listener(reply(true)))),
            );
        let card = div()
            .id("contained-ask-card")
            .role(Role::AlertDialog)
            .track_focus(&focus)
            .focus_trap("contained-ask-trap", &focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                if ev.keystroke.key == "escape" {
                    cx.stop_propagation();
                    this.contained_answer(false, window, cx);
                }
            }))
            .child(card);
        Some(
            div()
                .id("contained-ask")
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .p_4()
                .flex()
                .items_center()
                .justify_center()
                .bg(t.overlay)
                .occlude()
                .child(card)
                .into_any_element(),
        )
    }

    /// The reader's answer to the question.
    fn contained_answer(&mut self, agree: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.contain.ask = None;
        self.asked = false;
        let effects = self.rt.answer(agree);
        self.took(effects, cx);
        self.focus_back(0, window, cx);
        cx.notify();
    }

    /// Notifications in the top corner of a contained pane, each with a close button.
    pub(crate) fn contained_notes(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.contain.notes.is_empty() {
            return None;
        }
        let t = style::tokens(cx);
        let notes: Vec<AnyElement> = self
            .contain
            .notes
            .clone()
            .into_iter()
            .map(|(n, text, tone, _)| {
                let color = match tone {
                    Tone::Success => t.success,
                    Tone::Warning => t.warning,
                    Tone::Danger => t.danger,
                    // Deliberate fallback for a variant a later release may add.
                    _ => t.info,
                };
                // Announced as it appears; presses on it stay on it.
                self.surface(cx)
                    .id(ui::ElementId::Name(
                        format!("contained-note-box-{n}").into(),
                    ))
                    .test_support()
                    .role(Role::Alert)
                    .aria_label(text.clone())
                    .occlude()
                    .w_full()
                    .p_3()
                    .flex()
                    .gap_2()
                    .items_start()
                    .child(div().mt_1().size_2().rounded_full().bg(color).flex_none())
                    .child(div().flex_1().min_w_0().text_sm().child(text))
                    .child(
                        Button::new(ui::ElementId::Name(format!("contained-note-{n}").into()))
                            .ghost()
                            .xsmall()
                            .icon(style::remove_icon())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.contain.notes.retain(|(m, ..)| *m != n);
                                cx.notify();
                            })),
                    )
                    .into_any_element()
            })
            .collect();
        Some(
            div()
                .absolute()
                .top_0()
                .right_0()
                .p_2()
                .w(style::size(80))
                .max_w_full()
                .flex()
                .flex_col()
                .gap_2()
                .children(notes)
                .into_any_element(),
        )
    }
}
