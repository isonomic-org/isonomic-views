// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A `Menu` and a `ContextMenu` in a contained pane: their lines (see `menu_lines.rs`) as the
//! rows of the pane's own list popup (see `contain_parts.rs`).
//!
//! A submenu opens in place, under its row and indented, so that it never needs room beside
//! the menu that the pane may not have: Right (or Enter, or a press) on its row opens it and
//! moves to its first item; Left on one of its items, or on its open row, closes it. Choosing
//! an item closes the whole menu. A context menu opens at the pointer on a right press.

use std::{collections::HashSet, rc::Rc};

use ui::{
    AnyElement, Bounds, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, Role, StatefulInteractiveElement, Styled,
    accesskit::Toggled,
    base::A11yDisabledExt,
    component::{Disableable, Icon},
    div, px,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{
    ViewPane,
    contain_parts::{Row, UNSET},
    menu_lines::Line,
    pane::StateKey,
    style,
};

/// The submenus of the open contained menu.
#[derive(Default)]
pub(crate) struct Subs {
    /// The submenus shown open, by their `Menu` node and loop instance.
    pub open: HashSet<StateKey>,
    /// For each row of the open list: the submenu it opens, and the submenu it stands in.
    pub rows: Vec<(Option<StateKey>, Option<StateKey>)>,
    /// Where a right press opened each context menu, in the window.
    pub at: Vec<(StateKey, Bounds<Pixels>)>,
}

impl ViewPane {
    /// The rows of `lines`, `level` submenus deep inside the submenu `parent`.
    fn menu_rows(
        &mut self,
        lines: Vec<Line>,
        (level, parent): (u8, Option<StateKey>),
        rows: &mut Vec<Row>,
        subs: &mut Vec<(Option<StateKey>, Option<StateKey>)>,
    ) {
        for line in lines {
            match line {
                Line::Rule => {
                    rows.push(Row {
                        rule: true,
                        ..Row::default()
                    });
                    subs.push((None, parent.clone()));
                }
                Line::Group(label, lines) => {
                    // The heading and the rows under it make one group, named by the heading.
                    let (from, gid) = (rows.len(), rows.len());
                    rows.push(Row {
                        label,
                        heading: true,
                        level,
                        ..Row::default()
                    });
                    subs.push((None, parent.clone()));
                    self.menu_rows(lines, (level, parent.clone()), rows, subs);
                    // Inner groups put their own index in first, so each row's list goes from
                    // the outermost group in.
                    for r in &mut rows[from..] {
                        r.groups.insert(0, gid);
                    }
                }
                Line::Item(it) => {
                    let radio = it.pick.is_some();
                    rows.push(Row {
                        label: it.label.clone(),
                        checked: it.checked,
                        icon: it.icon.clone(),
                        danger: it.danger,
                        disabled: it.disabled,
                        shortcut: it.shortcut.clone(),
                        radio,
                        level,
                        act: Some(Rc::new(move |this: &mut ViewPane, cx| it.run(this, cx))),
                        ..Row::default()
                    });
                    subs.push((None, parent.clone()));
                }
                Line::Sub(sub) => {
                    let key = self.key(sub.id, &sub.frame);
                    let open = !sub.disabled && self.contain.subs.open.contains(&key);
                    let k = key.clone();
                    rows.push(Row {
                        label: sub.label,
                        icon: sub.icon,
                        disabled: sub.disabled,
                        sub: Some(open),
                        level,
                        stay: true,
                        act: Some(Rc::new(move |this: &mut ViewPane, cx| {
                            this.sub_toggle(&k, cx)
                        })),
                        ..Row::default()
                    });
                    subs.push((Some(key.clone()), parent.clone()));
                    if open {
                        self.menu_rows(sub.lines, (level + 1, Some(key)), rows, subs);
                    }
                }
            }
        }
    }

    fn sub_toggle(&mut self, key: &StateKey, cx: &mut Context<Self>) {
        if !self.contain.subs.open.remove(key) {
            self.contain.subs.open.insert(key.clone());
        }
        cx.notify();
    }

    /// Right or Left on the open menu: open the submenu of the row the keys are on and go to
    /// its first item, or close the submenu the row stands in (or the row's own, when open)
    /// and go to its row. True when the key was used.
    pub(crate) fn sub_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let at = self.contain.active;
        let Some((own, parent)) = self.contain.subs.rows.get(at).cloned() else {
            return false;
        };
        let can = |this: &Self, i: usize| this.contain.rows.get(i).is_some_and(Option::is_some);
        match key {
            "right" => {
                let Some(own) = own.filter(|_| can(self, at)) else {
                    return false;
                };
                self.contain.subs.open.insert(own.clone());
                // The rows of the submenu are made in the next frame; the first of them that
                // can be chosen follows its row.
                self.contain.active = at + 1;
                cx.notify();
                true
            }
            "left" => {
                let close = match own {
                    Some(o) if self.contain.subs.open.contains(&o) => o,
                    _ => match parent {
                        Some(p) => p,
                        None => return false,
                    },
                };
                self.contain.subs.open.remove(&close);
                let row = self
                    .contain
                    .subs
                    .rows
                    .iter()
                    .position(|(o, _)| o.as_ref() == Some(&close));
                self.contain.active = row.unwrap_or(UNSET);
                cx.notify();
                true
            }
            _ => false,
        }
    }

    /// What a row of a menu adds to the list's row: its indent, the submenu mark, the key
    /// hint, its radio state, and its disabled state for assistive technology.
    pub(crate) fn menu_row<E>(&self, row: E, r: &Row) -> AnyElement
    where
        E: StatefulInteractiveElement + Styled + ParentElement + A11yDisabledExt,
    {
        let mut row = row.pl(style::step(2) + style::step(4) * f32::from(r.level));
        if r.radio {
            row = row.role(Role::MenuItemRadio).aria_toggled(if r.checked {
                Toggled::True
            } else {
                Toggled::False
            });
        }
        if let Some(open) = r.sub {
            row = row
                .aria_expanded(open)
                .child(div().flex_1())
                .child(Icon::new(style::submenu_icon(open)));
        } else if let Some(hint) = r.shortcut.as_deref().and_then(style::key_hint) {
            row = row
                .aria_keyshortcuts(r.shortcut.clone().unwrap_or_default())
                .child(div().flex_1())
                .child(hint);
        }
        row.a11y_disabled(r.disabled).into_any_element()
    }

    /// The rows of a menu whose children are `kids`, and what each row stands in.
    fn open_rows(&mut self, kids: &[NodeId], frame: &Frame) -> Vec<Row> {
        let lines = self.lines(kids, frame, 1);
        let (mut rows, mut subs) = (Vec::new(), Vec::new());
        self.menu_rows(lines, (0, None), &mut rows, &mut subs);
        self.contain.subs.rows = subs;
        rows
    }

    /// A `Menu` in a contained pane.
    pub(crate) fn contained_menu(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let opener = self.opener(id, frame);
        let kids = self.kid_ids(id);
        let empty = self.lines(&kids, frame, 1).is_empty();
        if self.flag(id, "disabled", frame) || empty {
            return opener.disabled(true).into_any_element();
        }
        let key = self.key(id, frame);
        let k = key.clone();
        // Escape, or a choice, gives the focus back to the button.
        let open = self.contain.list.as_ref() == Some(&key);
        let focus = self.opener_focus(&key, open, cx);
        let opener = opener
            .track_focus(&focus)
            .on_click(cx.listener(move |this, _, w, cx| this.list_toggle(&k, w, cx)));
        let el = self.anchored(key.clone(), opener.into_any_element());
        if !open {
            return el;
        }
        let rows = self.open_rows(&kids, frame);
        let end = self.s(id, "align", frame).as_deref() == Some("end");
        self.list_popup(&key, (Role::Menu, None), rows, end, cx);
        el
    }

    /// A `ContextMenu` in a contained pane: its content, and its menu at the pointer after a
    /// right press on it.
    pub(crate) fn contained_context(
        &mut self,
        id: NodeId,
        frame: &Frame,
        content: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        let kids = self.kid_ids(id);
        let k = key.clone();
        let el = div()
            .id(self.eid(id, frame))
            .children(content)
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, w, cx| {
                    cx.stop_propagation();
                    let at = Bounds::new(e.position, ui::size(px(1.), px(1.)));
                    this.contain.subs.at.retain(|(o, _)| o != &k);
                    this.contain.subs.at.push((k.clone(), at));
                    if this.contain.list.as_ref() == Some(&k) {
                        // A second right press moves the open menu.
                        cx.notify();
                    } else {
                        this.list_toggle(&k, w, cx);
                    }
                }),
            )
            .into_any_element();
        if self.contain.list.as_ref() != Some(&key) {
            return el;
        }
        let at = self
            .contain
            .subs
            .at
            .iter()
            .find(|(o, _)| o == &key)
            .map(|(_, b)| *b);
        let rows = self.open_rows(&kids, frame);
        if let Some(at) = at
            && !rows.is_empty()
        {
            // The popup goes beside the point pressed, not beside a drawn opener.
            self.contain.anchors.borrow_mut().insert(key.clone(), at);
            self.list_popup(&key, (Role::Menu, None), rows, false, cx);
        }
        el
    }

    /// The children of a `ContextMenu` that are its content: all but its menu's lines.
    pub(crate) fn context_content(&self, id: NodeId) -> Vec<NodeId> {
        let doc = self.rt.doc();
        self.kid_ids(id)
            .into_iter()
            .filter(|k| {
                doc.node(*k)
                    .is_some_and(|n| !crate::menu_lines::MENU_PARTS.contains(&n.tag.as_str()))
            })
            .collect()
    }

    fn kid_ids(&self, id: NodeId) -> Vec<NodeId> {
        self.rt
            .doc()
            .node(id)
            .map(|n| n.children.clone())
            .unwrap_or_default()
    }
}
