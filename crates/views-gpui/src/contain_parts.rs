// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The popups a contained pane draws itself (see `contain.rs`): `Popover`, `Menu`, `Tooltip`,
//! the list of a `Select`, `Dialog`, the question of `confirm` and notifications.

use std::rc::Rc;

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window,
    component::{
        Disableable, Icon, Sizable,
        button::{Button, ButtonVariants},
        h_flex, v_flex,
    },
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::{Frame, Tone};

use crate::{
    ViewPane,
    menu::Line,
    style,
    widgets::{options, same_choice},
};

use crate::contain::Close;

/// What one row of a list popup shows.
#[derive(Default)]
pub(crate) struct Row {
    pub label: String,
    pub checked: bool,
    pub icon: Option<String>,
    pub danger: bool,
    pub disabled: bool,
    /// A press keeps the list open (a choice of several).
    pub stay: bool,
}

impl ViewPane {
    fn end_aligned(&self, id: NodeId, frame: &Frame) -> bool {
        self.s(id, "align", frame).as_deref() == Some("end")
    }

    /// A `Popover` in a contained pane.
    pub(crate) fn contained_popover(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let opener = self.opener(id, frame);
        if self.flag(id, "disabled", frame) {
            return opener.disabled(true).into_any_element();
        }
        let key = self.key(id, frame);
        let open = if self.rt.has(id, "bind") {
            self.flag(id, "bind", frame)
        } else {
            self.popped.contains(&key)
        };
        let f = frame.clone();
        let opener = opener.on_click(cx.listener(move |this, _, _, cx| {
            this.popover_set(id, &f, !open, cx);
        }));
        let el = self.anchored(key.clone(), opener.into_any_element());
        if open {
            self.popovers_met.insert(key.clone());
            let slot = self.layer_slot();
            let body = self.popover_body(id, frame, window, cx);
            let width = match self.s(id, "width", frame).as_deref() {
                Some("sm") => style::size(56),
                Some("lg") => style::size(96),
                _ => style::size(72),
            } + style::step(3) * 2.;
            let end = self.end_aligned(id, frame);
            let f = frame.clone();
            let close: Close = Rc::new(move |this, cx| this.popover_set(id, &f, false, cx));
            let body = self.surface(cx).p_3().child(body).into_any_element();
            self.popup_at(
                slot,
                &key,
                |p| p.popup(Some(width), end, false),
                body,
                close,
                cx,
            );
        }
        el
    }

    pub(crate) fn list_close() -> Close {
        Rc::new(|this, cx| {
            this.contain.list = None;
            cx.notify();
        })
    }

    pub(crate) fn list_toggle(&mut self, key: &crate::pane::StateKey, cx: &mut Context<Self>) {
        let open = self.contain.list.as_ref() == Some(key);
        self.contain.list = (!open).then(|| key.clone());
        cx.notify();
    }

    /// One row of a list popup: a press runs `act` and closes the list.
    pub(crate) fn list_row(
        &self,
        eid: ui::ElementId,
        r: Row,
        act: impl Fn(&mut ViewPane, &mut Context<ViewPane>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Row {
            label,
            checked,
            icon,
            danger,
            disabled,
            stay,
        } = r;
        let t = style::tokens(cx);
        let mark = div().w(style::step(4)).children(
            checked
                .then(|| style::icon("check").map(Icon::new))
                .flatten(),
        );
        let mut row = h_flex()
            .id(eid)
            .w_full()
            .gap_2()
            .px_2()
            .py_1()
            .rounded(t.radius)
            .text_sm()
            .child(mark)
            .children(icon.as_deref().and_then(style::icon).map(Icon::new))
            .child(label);
        if danger {
            row = row.text_color(t.danger);
        }
        if disabled {
            return row.opacity(0.5).into_any_element();
        }
        row.cursor_pointer()
            .hover(move |s| s.bg(t.accent))
            .on_click(cx.listener(move |this, _, _, cx| {
                if !stay {
                    this.contain.list = None;
                }
                act(this, cx);
                cx.notify();
            }))
            .into_any_element()
    }

    /// A `Menu` in a contained pane.
    pub(crate) fn contained_menu(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let opener = self.opener(id, frame);
        let kids = self
            .rt
            .doc()
            .node(id)
            .map(|n| n.children.clone())
            .unwrap_or_default();
        let mut lines = Vec::new();
        self.lines(&kids, frame, &mut lines);
        if self.flag(id, "disabled", frame) || lines.is_empty() {
            return opener.disabled(true).into_any_element();
        }
        let key = self.key(id, frame);
        let k = key.clone();
        let opener = opener.on_click(cx.listener(move |this, _, _, cx| this.list_toggle(&k, cx)));
        let el = self.anchored(key.clone(), opener.into_any_element());
        if self.contain.list.as_ref() != Some(&key) {
            return el;
        }
        let slot = self.layer_slot();
        let t = style::tokens(cx);
        let mut rows = Vec::new();
        for (n, line) in lines.into_iter().enumerate() {
            match line {
                Line::Rule => rows.push(
                    div()
                        .my_1()
                        .h(style::hairline())
                        .bg(t.border)
                        .into_any_element(),
                ),
                Line::Item {
                    id: item,
                    frame: f,
                    label,
                    icon,
                    danger,
                    checked,
                    disabled,
                } => rows.push(self.list_row(
                    self.eid_as(&format!("mi{n}-"), id, frame),
                    Row {
                        label,
                        checked,
                        icon,
                        danger,
                        disabled,
                        stay: false,
                    },
                    move |this, cx| this.fire(item, "onClick", &f, Value::Null, cx),
                    cx,
                )),
            }
        }
        let end = self.end_aligned(id, frame);
        let body = self
            .surface(cx)
            .p_1()
            .child(v_flex().children(rows))
            .into_any_element();
        self.popup_at(
            slot,
            &key,
            |p| p.popup(None, end, false),
            body,
            Self::list_close(),
            cx,
        );
        el
    }

    /// A one-choice `Select` in a contained pane: a button that opens its options.
    pub(crate) fn contained_select(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        let (labels, values) = options(&self.rt.eval(id, "options", frame));
        let cur = self.rt.eval(id, "bind", frame);
        let sel = values.iter().position(|v| same_choice(v, &cur));
        let shown = sel.and_then(|i| labels.get(i).cloned());
        self.note(id, frame, shown.as_deref().unwrap_or_default());
        let label = shown
            .or_else(|| self.s(id, "placeholder", frame))
            .unwrap_or_default();
        let disabled = self.flag(id, "disabled", frame);
        let k = key.clone();
        let mut opener = Button::new(self.eid(id, frame))
            .outline()
            .w_full()
            .label(label)
            .dropdown_caret(true)
            .disabled(disabled)
            .on_click(cx.listener(move |this, _, _, cx| this.list_toggle(&k, cx)));
        if let Some(name) = self.name(id, frame) {
            opener = opener.accessibility_label(name);
        }
        let el = self.anchored(key.clone(), opener.into_any_element());
        if disabled || self.contain.list.as_ref() != Some(&key) {
            return el;
        }
        let slot = self.layer_slot();
        let rows: Vec<AnyElement> = labels
            .into_iter()
            .zip(values)
            .enumerate()
            .map(|(n, (label, v))| {
                let f = frame.clone();
                self.list_row(
                    self.eid_as(&format!("so{n}-"), id, frame),
                    Row {
                        label,
                        checked: sel == Some(n),
                        ..Row::default()
                    },
                    move |this, cx| {
                        // Choosing the option already chosen changes nothing.
                        if !same_choice(&v, &this.rt.eval(id, "bind", &f)) {
                            let _ = this.rt.write_bind(id, &f, v.clone());
                            this.fire(id, "onChange", &f, v.clone(), cx);
                        }
                    },
                    cx,
                )
            })
            .collect();
        self.list_popup(slot, &key, rows, cx);
        el
    }

    /// The rows of an open list, in a popup below or above its opener `key`.
    pub(crate) fn list_popup(
        &mut self,
        slot: usize,
        key: &crate::pane::StateKey,
        rows: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) {
        let body = self
            .surface(cx)
            .p_1()
            .child(v_flex().children(rows))
            .into_any_element();
        self.popup_at(
            slot,
            key,
            |p| p.popup(None, false, false),
            body,
            Self::list_close(),
            cx,
        );
    }

    /// A `Tooltip` in a contained pane: its text shows beside its content while the pointer
    /// is over it.
    pub(crate) fn contained_tooltip(
        &mut self,
        id: NodeId,
        frame: &Frame,
        kids: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let text = self.s(id, "text", frame).unwrap_or_default();
        let key = self.key(id, frame);
        let k = key.clone();
        let el = h_flex()
            .id(self.eid(id, frame))
            .children(kids)
            .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                if *over {
                    this.contain.tip = Some(k.clone());
                } else if this.contain.tip.as_ref() == Some(&k) {
                    this.contain.tip = None;
                }
                cx.notify();
            }))
            .into_any_element();
        let el = self.anchored(key.clone(), el);
        if text.is_empty() || self.contain.tip.as_ref() != Some(&key) {
            return el;
        }
        let Some(p) = self.place(&key) else {
            cx.notify();
            return el;
        };
        let tip = p
            .popup(None, false, true)
            .min_w(ui::px(0.))
            .child(self.surface(cx).px_2().py_1().text_xs().child(text))
            .into_any_element();
        let slot = self.layer_slot();
        self.layer_put(slot, tip);
        el
    }

    /// The open dialogs of a contained pane, each over the pane with its content in a card.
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
            let outer_seen = std::mem::take(&mut self.seen);
            let outer = (self.truncated, self.no_select);
            let outer_forms = std::mem::take(&mut self.forms);
            self.in_dialog = true;
            self.no_select = false;
            self.start_budget();
            let kids: Vec<AnyElement> = self.kids(id, &frame, window, cx);
            self.in_dialog = false;
            self.forms = outer_forms;
            (self.truncated, self.no_select) = outer;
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
            let inst = frame.inst.clone();
            let close = move |this: &mut ViewPane, cx: &mut Context<ViewPane>| {
                crate::dialog::closed(this, id, &inst, cx);
                cx.notify();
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
                        .on_click(cx.listener(move |this, _, _, cx| close(this, cx))),
                );
            }
            let mut card = self
                .surface(cx)
                .rounded(t.radius_lg)
                .p_4()
                .w(width)
                .max_w_full()
                .max_h_full()
                .flex()
                .flex_col()
                .gap_3()
                .child(head);
            if let Some(text) = self.s(id, "description", &frame).filter(|t| !t.is_empty()) {
                card = card.child(div().text_sm().text_color(t.muted_foreground).child(text));
            }
            let card = card.child(v_flex().w_full().gap_3().children(kids));
            let mut scrim = div()
                .id(self.eid_as("ds", id, &frame))
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .p_4()
                .flex()
                .items_center()
                .justify_center()
                .bg(t.overlay)
                .occlude();
            if dismissible {
                scrim = scrim.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| close(this, cx)),
                );
            }
            let card = div()
                .id(self.eid_as("dc", id, &frame))
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(card);
            out.push(scrim.child(card).into_any_element());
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
                  _: &mut Window,
                  cx: &mut Context<ViewPane>| {
                this.contain.ask = None;
                this.asked = false;
                let effects = this.rt.answer(agree);
                this.took(effects, cx);
                cx.notify();
            }
        };
        let ok = Button::new("contained-ok").label(ask.ok.clone());
        let ok = match ask.tone {
            Tone::Danger => ok.danger(),
            Tone::Warning => ok.warning(),
            Tone::Success => ok.success(),
            Tone::Info => ok.primary(),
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
                            .outline()
                            .label(ask.cancel.clone())
                            .on_click(cx.listener(reply(false))),
                    )
                    .child(ok.on_click(cx.listener(reply(true)))),
            );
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
            .map(|(n, text, tone)| {
                let color = match tone {
                    Tone::Info => t.info,
                    Tone::Success => t.success,
                    Tone::Warning => t.warning,
                    Tone::Danger => t.danger,
                };
                self.surface(cx)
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
