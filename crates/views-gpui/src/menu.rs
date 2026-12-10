// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `Menu` and `Popover` components: a button that opens a menu of actions, or a small
//! panel of view content, beside itself. Both popups are the library's. A menu's items are
//! read when the button is drawn; a popover's content is built by the pane each time the
//! popup is drawn, so state inside works as it does in the view.

use std::collections::HashSet;

use ui::{
    Anchor, AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled,
    TestSupportExt,
    component::{
        Disableable, Sizable,
        button::{Button, ButtonVariants},
        menu::{DropdownMenu, PopupMenuItem},
        popover::Popover,
        v_flex,
    },
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::{Chain, Frame};

use crate::{ViewPane, pane::StateKey, style};

/// One line of a menu, read from the view when its button is drawn.
#[derive(Clone)]
pub(crate) enum Line {
    Item {
        id: NodeId,
        frame: Frame,
        label: String,
        icon: Option<String>,
        danger: bool,
        checked: bool,
        disabled: bool,
    },
    Rule,
}

impl ViewPane {
    /// The button that opens a menu or a popover: the node's label, icon, look and size.
    pub(crate) fn opener(&mut self, id: NodeId, frame: &Frame) -> Button {
        let label = self.s(id, "label", frame).unwrap_or_default();
        self.note(id, frame, &label);
        let mut b = Button::new(self.eid(id, frame)).label(label);
        b = match self.s(id, "variant", frame).as_deref() {
            Some("primary") => b.primary(),
            Some("danger") => b.danger(),
            Some("ghost") => b.ghost(),
            Some("outline") => b.outline(),
            _ => b,
        };
        b = match self.s(id, "size", frame).as_deref() {
            Some("sm") => b.small(),
            Some("lg") => b.large(),
            _ => b,
        };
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

    /// The lines of a menu: its items and dividers, with `If`, `Else` and `For` expanded in place.
    pub(crate) fn lines(&mut self, ids: &[NodeId], frame: &Frame, out: &mut Vec<Line>) {
        let mut chain = Chain::default();
        for &id in ids {
            let Some(n) = self.rt.doc().node(id) else {
                continue;
            };
            let kids = n.children.clone();
            if let Some(shown) = self.rt.branch(id, frame, &mut chain) {
                if shown {
                    self.lines(&kids, frame, out);
                }
                continue;
            }
            match n.tag.as_str() {
                "For" => {
                    for f in self.rt.for_frames(id, frame) {
                        self.lines(&kids, &f, out);
                    }
                }
                "Divider" => out.push(Line::Rule),
                "MenuItem" => {
                    let label = self.s(id, "label", frame).unwrap_or_default();
                    self.note(id, frame, &label);
                    out.push(Line::Item {
                        id,
                        frame: frame.clone(),
                        label,
                        icon: self.s(id, "icon", frame),
                        danger: self.s(id, "tone", frame).as_deref() == Some("danger"),
                        checked: self.flag(id, "checked", frame),
                        disabled: self.flag(id, "disabled", frame),
                    });
                }
                _ => {}
            }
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
        let mut lines = Vec::new();
        self.lines(&kids, frame, &mut lines);
        if self.flag(id, "disabled", frame) || lines.is_empty() {
            return opener.disabled(true).into_any_element();
        }
        let pane = cx.entity().downgrade();
        opener
            .dropdown_menu_with_anchor(self.anchor(id, frame), move |mut menu, _, _| {
                for line in &lines {
                    let Line::Item {
                        id,
                        frame,
                        label,
                        icon,
                        danger,
                        checked,
                        disabled,
                    } = line
                    else {
                        menu = menu.separator();
                        continue;
                    };
                    let mut item = PopupMenuItem::new(label.clone())
                        .checked(*checked)
                        .disabled(*disabled);
                    if let Some(icon) = icon.as_deref().and_then(style::icon) {
                        item = item.icon(icon);
                    }
                    if *danger {
                        item = item.destructive();
                    }
                    let (pane, id, frame) = (pane.clone(), *id, frame.clone());
                    menu = menu.item(item.on_click(move |_, _, cx| {
                        let _ = pane.update(cx, |pane, cx| {
                            pane.fire(id, "onClick", &frame, Value::Null, cx);
                        });
                    }));
                }
                menu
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
