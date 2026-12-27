// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Events from the pointer and the keyboard: `onKey` on the root, `onHover` on containers and
//! buttons, and `onFocus` and `onBlur` on the text and number fields.

use ui::{
    AnyElement, App, Context, Div, FocusHandle, Focusable, InteractiveElement, IntoElement,
    KeyDownEvent, StatefulInteractiveElement, TestSupportExt, Window,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::{Frame, ON_BLUR, ON_FOCUS, ON_HOVER, ON_KEY, key_name};

use crate::{ViewPane, pane::Slot};

impl ViewPane {
    /// A key went down while the view, or something in it, has the focus: run the root's
    /// `onKey` if it wants that key. A key that types is the field's while a control that
    /// takes typed text has the focus. The key goes on to the control either way.
    pub(crate) fn key_down(
        &mut self,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Escape hides the tooltip the pointer shows before anything else sees it.
        if ev.keystroke.key == "escape" && self.tip_escape(cx) {
            cx.stop_propagation();
            return;
        }
        // Nothing in the view took Escape: the app that holds it may take the focus back.
        if ev.keystroke.key == "escape" && !self.modal_open() {
            cx.emit(crate::ViewEvent::Escaped);
        }
        if self.select_all_key(ev, window, cx) || self.undo_key(ev, window, cx) {
            cx.stop_propagation();
            return;
        }
        let Some(root) = self.rt.doc().root else {
            return;
        };
        if !self.rt.has(root, ON_KEY) || self.modal_open() {
            return;
        }
        let (k, m) = (&ev.keystroke, ev.keystroke.modifiers);
        let Some(name) = key_name(
            &k.key,
            k.key_char.as_deref(),
            m.control,
            m.alt,
            m.shift,
            m.platform,
        ) else {
            return;
        };
        let in_field = self.typing_has_focus(window, cx);
        let effects = self.rt.key(root, &Frame::root(), &name, in_field);
        if !effects.is_empty() {
            self.took(effects, cx);
            cx.notify();
        }
    }

    /// Whether a control that takes typed text has the focus: a text, number, tags or code
    /// field, or a combobox. A focused button, checkbox or select takes no typing, so its
    /// keys are the view's.
    #[doc(hidden)]
    pub fn typing_has_focus(&self, window: &Window, cx: &App) -> bool {
        (self.held.values())
            .filter_map(|held| slot_focus(&held.slot, cx))
            .any(|h| h.contains_focused(window, cx))
    }

    /// Undo or redo the reader's last step with the platform's keys (cmd with z on macOS, ctrl
    /// with z elsewhere, with shift or y to redo), unless a field that takes typing has the focus: there the
    /// keys undo the typing. Whether a step was taken.
    fn undo_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let (k, m) = (ev.keystroke.key.as_str(), ev.keystroke.modifiers);
        // On macOS the keys are cmd with z; elsewhere ctrl with z.
        let cmd = if cfg!(target_os = "macos") {
            m.platform && !m.control
        } else {
            m.control
        };
        let back = match (k, m.shift) {
            ("z", false) => true,
            ("z", true) | ("y", false) => false,
            _ => return false,
        };
        if !cmd || m.alt || self.modal_open() || self.typing_has_focus(window, cx) {
            return false;
        }
        let effects = if back { self.rt.undo() } else { self.rt.redo() };
        if effects.is_empty() {
            return false;
        }
        self.took(effects, cx);
        cx.notify();
        true
    }

    /// Give a container its `onHover`, when it has one, and the element ID a container
    /// capped by a `max-h-N` class scrolls with.
    pub(crate) fn hovered(
        &mut self,
        mut el: Div,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !self.rt.has(id, ON_HOVER) {
            if crate::style::scrolls(&mut el) {
                return el.id(self.eid_as("scroll", id, frame)).into_any_element();
            }
            return el.into_any_element();
        }
        el.id(self.eid_as("hover", id, frame))
            .test_support()
            .on_hover(self.on_hover(id, frame, cx))
            .into_any_element()
    }

    /// What the pointer coming over `id` or leaving it does. Nothing while it is `disabled`,
    /// as a disabled field says nothing of its focus.
    pub(crate) fn on_hover(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> impl Fn(&bool, &mut Window, &mut ui::App) + 'static {
        let f = frame.clone();
        cx.listener(move |this, inside: &bool, _, cx| {
            if this.flag(id, "disabled", &f) {
                return;
            }
            let effects = this.rt.hover(id, &f, *inside);
            this.took(effects, cx);
            cx.notify();
        })
    }

    /// A field took the focus (`on`) or lost it: run its `onFocus` or `onBlur` with its value.
    pub(crate) fn focused(
        &mut self,
        id: NodeId,
        f: &Frame,
        on: bool,
        v: Value,
        cx: &mut Context<Self>,
    ) {
        // A field disabled while it had the focus still forgets the value it took it with.
        self.visited(id, f, on);
        if self.flag(id, "disabled", f) {
            return;
        }
        let v = self.rt.fit_text(v).0;
        self.fire(id, if on { ON_FOCUS } else { ON_BLUR }, f, v, cx);
    }
}

impl ViewPane {
    /// The element the pointer goes over to hover `id`. For tests.
    #[doc(hidden)]
    pub fn hover_id(&self, id: NodeId, frame: &Frame) -> ui::ElementId {
        match self.rt.doc().node(id) {
            Some(n) if n.is("Button") => self.eid(id, frame),
            _ => self.eid_as("hover", id, frame),
        }
    }

    /// Whether something in the view, not the view itself, has the focus. For tests.
    #[doc(hidden)]
    pub fn child_has_focus(&self, window: &Window, cx: &App) -> bool {
        self.focus
            .as_ref()
            .is_some_and(|f| !f.is_focused(window) && f.contains_focused(window, cx))
    }

    /// Give the view as a whole the focus, as a press on its background does.
    pub fn focus_view(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focus = self.focus.get_or_insert_with(|| cx.focus_handle()).clone();
        focus.focus(window, cx);
    }

    /// A press anywhere in the view gives it the focus, unless something in it took it, so
    /// its keys reach `onKey`.
    pub(crate) fn pressed_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(f) = self.focus.clone()
            && !f.contains_focused(window, cx)
        {
            f.focus(window, cx);
        }
    }
}

/// The focus of a control that takes typed text, if `slot` holds one.
pub(crate) fn slot_focus(slot: &Slot, cx: &App) -> Option<FocusHandle> {
    Some(match slot {
        Slot::Input(e) | Slot::Number(e) => e.read(cx).focus_handle(cx),
        Slot::Area(e) => e.read(cx).focus_handle(cx),
        Slot::Code(e, ..) => e.read(cx).focus_handle(cx),
        Slot::Combo(e, _) => e.read(cx).focus_handle(cx),
        _ => return None,
    })
}
