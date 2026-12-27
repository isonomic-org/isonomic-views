// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `Menu` and `Popover` components: a button that opens a menu of actions, or a small
//! panel of view content, beside itself; and `ContextMenu`, whose menu opens at the pointer on
//! a right press. Over the window these popups are the library's. A menu's items are
//! read when the button is drawn; a popover's content is built by the pane each time the
//! popup is drawn, so state inside works as it does in the view.

use std::collections::HashSet;

use ui::{
    Anchor, AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled,
    TestSupportExt,
    component::{
        Disableable,
        button::Button,
        menu::{ContextMenuExt, DropdownMenu},
        popover::Popover,
        v_flex,
    },
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, pane::StateKey, style};

impl ViewPane {
    /// The button that opens a menu or a popover: the node's label, icon, look and size.
    pub(crate) fn opener(&mut self, id: NodeId, frame: &Frame) -> Button {
        let label = self.s(id, "label", frame).unwrap_or_default();
        self.note(id, frame, &label);
        // The menu of a split button opens from a caret named by its label, in the look
        // and size of the split button's own button.
        let (b, from) = match self.split_main(id) {
            Some(main) => (
                Button::new(self.eid(id, frame))
                    .dropdown_caret(true)
                    .accessibility_label(label),
                main,
            ),
            None => (Button::new(self.eid(id, frame)).label(label), id),
        };
        let mut b = crate::buttons::looks(
            b,
            self.s(from, "variant", frame).as_deref(),
            self.s(from, "size", frame).as_deref(),
        );
        if let Some(icon) = self.s(id, "icon", frame).and_then(|n| style::icon(&n)) {
            b = b.icon(icon);
        }
        b
    }

    fn anchor(&self, id: NodeId, frame: &Frame) -> Anchor {
        match self.s(id, "align", frame).as_deref() {
            Some("end") => Anchor::TopRight,
            _ => Anchor::TopLeft,
        }
    }

    pub(crate) fn menu_el(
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
        let lines = self.lines(&kids, frame, 1);
        if self.flag(id, "disabled", frame) || lines.is_empty() {
            return opener.disabled(true).into_any_element();
        }
        let pane = cx.entity().downgrade();
        opener
            .dropdown_menu_with_anchor(self.anchor(id, frame), move |menu, window, cx| {
                crate::menu_lines::fill(menu, &lines, &pane, window, cx)
            })
            .into_any_element()
    }

    /// A `ContextMenu` over the window: its content, with the library's menu at the pointer
    /// on a right press.
    pub(crate) fn context_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        content: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let kids = self
            .rt
            .doc()
            .node(id)
            .map(|n| n.children.clone())
            .unwrap_or_default();
        let lines = self.lines(&kids, frame, 1);
        let el = div().id(self.eid(id, frame)).children(content);
        if lines.is_empty() {
            return el.into_any_element();
        }
        let pane = cx.entity().downgrade();
        el.context_menu(move |menu, window, cx| {
            crate::menu_lines::fill(menu, &lines, &pane, window, cx)
        })
        .into_any_element()
    }

    pub(crate) fn popover_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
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
        if open {
            self.popovers_met.insert(key.clone());
        }
        let pane = cx.entity().downgrade();
        let (f, f3) = (frame.clone(), frame.clone());
        let on_change = pane.clone();
        let f2 = frame.clone();
        let el = Popover::new(self.eid_as("p", id, frame))
            .trigger(opener)
            .anchor(self.anchor(id, frame))
            .open(open)
            .on_open_change(move |open, _, cx| {
                let _ = on_change.update(cx, |pane, cx| pane.popover_set(id, &f, *open, cx));
            })
            .content(move |_, window, cx| {
                pane.update(cx, |pane, cx| pane.popover_body(id, &f2, window, cx))
                    .unwrap_or_else(|_| div().into_any_element())
            })
            .into_any_element();
        if !open {
            return el;
        }
        // Its button gone out of sight: it closes.
        let hidden: crate::sight::Hidden =
            std::rc::Rc::new(move |this, _, cx| this.popover_set(id, &f3, false, cx));
        self.watch_sight(key, el, hidden, cx)
    }

    /// The reader opened or closed the popover: state follows.
    pub(crate) fn popover_set(
        &mut self,
        id: NodeId,
        frame: &Frame,
        open: bool,
        cx: &mut Context<Self>,
    ) {
        let key = self.key(id, frame);
        if self.rt.has(id, "bind") {
            let _ = self.rt.write_bind(id, frame, Value::Bool(open));
        } else if open {
            self.popped.insert(key);
        } else {
            self.popped.remove(&key);
        }
        cx.notify();
    }

    /// The content of an open popover. Like a dialog's, it is built outside the pane's own
    /// frame: it gets its own record of the state it used, and leaves the frame's flags alone.
    pub(crate) fn popover_body(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut ui::Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let outer_seen = std::mem::take(&mut self.seen);
        let outer = (
            self.truncated,
            self.no_select,
            self.in_dialog,
            self.one_line,
        );
        self.one_line = false;
        // Like a dialog, a popover is a surface of its own: no form around it reaches in.
        let outer_forms = std::mem::take(&mut self.forms);
        self.in_dialog = true;
        self.no_select = false;
        self.start_budget();
        let kids: Vec<AnyElement> = self.kids(id, frame, window, cx);
        self.forms = outer_forms;
        (
            self.truncated,
            self.no_select,
            self.in_dialog,
            self.one_line,
        ) = outer;
        let seen = std::mem::replace(&mut self.seen, outer_seen);
        let key = self.key(id, frame);
        self.popovers_met.insert(key.clone());
        self.popovers.insert(key, seen);
        let width = match self.s(id, "width", frame).as_deref() {
            Some("sm") => style::size(56),
            Some("lg") => style::size(96),
            _ => style::size(72),
        };
        v_flex()
            .id(self.popup_id(id, frame))
            .test_support()
            .w(width)
            .gap_3()
            .children(kids)
            .into_any_element()
    }

    /// At the start of a frame: forget the popovers the last frame did not show open.
    pub(crate) fn sweep_popovers(&mut self) {
        let met: HashSet<StateKey> = std::mem::take(&mut self.popovers_met);
        // A popover that closed may be told again when its button next goes out of sight.
        self.unseen.borrow_mut().retain(|k| met.contains(k));
        self.popovers.retain(|k, _| met.contains(k));
        let doc = self.rt.doc();
        self.popped.retain(|k| doc.nodes.contains_key(&k.0));
        self.months.retain(|k, _| doc.nodes.contains_key(&k.0));
    }

    /// The element ID of the button a `Menu` or `Popover` node draws. For tests.
    #[doc(hidden)]
    pub fn opener_id(&self, id: NodeId, frame: &Frame) -> ui::ElementId {
        self.eid(id, frame)
    }

    /// How many popovers are open with content built. For tests and the report.
    #[doc(hidden)]
    pub fn open_popovers(&self) -> usize {
        self.popovers.len()
    }
}
