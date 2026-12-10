// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `Tooltip` component: its children in a row, and its text beside them while the pointer
//! rests on them or while one of them has the focus the keyboard gave it. Escape, a press on
//! them, or the pointer leaving (the focus leaving, for a tooltip the keys opened) hides it;
//! after Escape or a press it stays hidden until both the pointer and the focus have left. A
//! long text wraps at [`tip_width`]. In a contained pane the pane draws the tooltip
//! in its layer (see `contain.rs`); otherwise the window shows it, after the library's delay
//! for the pointer and at once for the keys.

use std::collections::HashSet;

use ui::{
    Anchor, AnyElement, Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    Role, SharedString, StatefulInteractiveElement, Styled, TestSupportExt, Window, anchored,
    component::{h_flex, tooltip::Tooltip},
    deferred, div,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, pane::StateKey, style};

/// The widest a tooltip grows before its text wraps.
pub(crate) fn tip_width() -> ui::Pixels {
    style::size(64)
}

/// What the pane keeps for its tooltips.
#[derive(Default)]
pub(crate) struct Tips {
    /// The tooltip the pointer is over.
    pub hover: Option<StateKey>,
    /// The tooltips the keyboard's focus on a child holds open.
    pub keyed: HashSet<StateKey>,
    /// The tooltips Escape or a press hid, until the pointer and the focus leave them.
    pub off: HashSet<StateKey>,
    /// Whether the last frame drew a tooltip in the pane's layer.
    pub shown: bool,
    /// The tooltips built in this frame and in the one before (a dialog's content over the
    /// window is built when the window draws it, which may be between the pane's frames).
    drawn: HashSet<StateKey>,
    drawn_before: HashSet<StateKey>,
}

impl Tips {
    /// At the start of a frame: forget the tooltips whose node is gone or that the last two
    /// frames did not build (a false `If` took them away), so none of them takes Escape.
    pub fn keep(&mut self, kept: &dyn Fn(&StateKey) -> bool) {
        let (now, before) = (&self.drawn, &self.drawn_before);
        let keep = |k: &StateKey| kept(k) && (now.contains(k) || before.contains(k));
        self.hover = self.hover.take().filter(|k| keep(k));
        self.keyed.retain(|k| keep(k));
        self.off.retain(|k| keep(k));
        self.drawn_before = std::mem::take(&mut self.drawn);
    }

    /// Hide what is shown. True when something was.
    fn hide(&mut self) -> bool {
        let shown: Vec<StateKey> = self.hover.iter().chain(&self.keyed).cloned().collect();
        let any = shown.iter().any(|k| !self.off.contains(k));
        self.off.extend(shown);
        any
    }
}

impl ViewPane {
    /// A `Tooltip` node with its children built.
    pub(crate) fn tooltip_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        kids: Vec<AnyElement>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // An empty or blank text shows no tooltip at all, not an empty box.
        let text = self.s(id, "text", frame).filter(|t| !t.trim().is_empty());
        let key = self.key(id, frame);
        let focus = self.popup_focus(&key, cx);
        let within = focus.contains_focused(window, cx) && !focus.is_focused(window);
        let has = text.is_some();
        let tips = &mut self.contain.tips;
        tips.drawn.insert(key.clone());
        // Focus the keys gave a child opens it; it stays while that child keeps the focus. A
        // tooltip with no text is never noted as shown, so Escape goes on past it.
        if has && within && (tips.keyed.contains(&key) || window.last_input_was_keyboard()) {
            tips.keyed.insert(key.clone());
        } else {
            tips.keyed.remove(&key);
        }
        let hovered = tips.hover.as_ref() == Some(&key);
        if !hovered && !within {
            tips.off.remove(&key);
        }
        let keyed = tips.keyed.contains(&key) && !tips.off.contains(&key);
        let shown = !tips.off.contains(&key) && (keyed || hovered);
        let (k, k2) = (key.clone(), key.clone());
        let mut el = h_flex()
            .id(self.eid(id, frame))
            .track_focus(&focus)
            .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                let tips = &mut this.contain.tips;
                if *over && has {
                    tips.hover = Some(k.clone());
                } else if tips.hover.as_ref() == Some(&k) {
                    tips.hover = None;
                }
                cx.notify();
            }))
            .capture_any_mouse_down(cx.listener(move |this, _, _, cx| {
                if has {
                    this.contain.tips.off.insert(k2.clone());
                    cx.notify();
                }
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" && this.tip_escape(cx) {
                    cx.stop_propagation();
                }
            }))
            .children(kids);
        let Some(text) = text else {
            return el.into_any_element();
        };
        if self.contained() {
            let el = self.anchored(key.clone(), el.into_any_element());
            if shown && let Some(p) = self.place(&key) {
                let tip = p
                    .popup(None, false, true)
                    .min_w(ui::px(0.))
                    .child(self.tip_box(id, frame, &text, cx));
                let slot = self.layer_slot();
                self.layer_put(slot, tip.into_any_element());
                self.contain.tips.shown = true;
                self.note_open(&key);
            }
            return el;
        }
        if keyed {
            // Above the children, kept inside the window.
            let tip = anchored()
                .anchor(Anchor::BottomLeft)
                .snap_to_window_with_margin(style::step(1))
                .child(div().pb_1().child(self.tip_box(id, frame, &text, cx)));
            el = el
                .relative()
                .child(div().absolute().top_0().left_0().child(deferred(tip)));
        } else if !self.contain.tips.off.contains(&key) {
            let (tip_id, text) = (self.popup_id(id, frame), SharedString::from(text));
            el = el.tooltip(move |window, cx| {
                let (tip_id, text) = (tip_id.clone(), text.clone());
                Tooltip::element(move |_, _| {
                    div()
                        .id(tip_id.clone())
                        .test_support()
                        .role(Role::Tooltip)
                        .aria_label(text.clone())
                        .max_w(tip_width())
                        .child(text.clone())
                })
                .build(window, cx)
            });
        }
        el.into_any_element()
    }

    /// The box with a tooltip's text, which wraps when it is long.
    fn tip_box(&self, id: NodeId, frame: &Frame, text: &str, cx: &Context<Self>) -> AnyElement {
        self.surface(cx)
            .id(self.popup_id(id, frame))
            .test_support()
            .role(Role::Tooltip)
            .aria_label(text.to_string())
            .max_w(tip_width())
            .px_2()
            .py_1()
            .text_xs()
            .child(text.to_string())
            .into_any_element()
    }

    /// Escape: hide the tooltip shown, if one is. True when one was.
    pub(crate) fn tip_escape(&mut self, cx: &mut Context<Self>) -> bool {
        let hid = self.contain.tips.hide();
        if hid {
            cx.notify();
        }
        hid
    }

    /// The element ID of what a `Popover` or `Tooltip` node shows when it is open: the
    /// popover's content, or the tooltip's box. For tests.
    #[doc(hidden)]
    pub fn popup_id(&self, id: NodeId, frame: &Frame) -> ui::ElementId {
        self.eid_as("pop", id, frame)
    }
}
