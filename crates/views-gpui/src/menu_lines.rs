// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The lines of a menu, read from the view when its button is drawn: items, dividers, the
//! choices of a `MenuRadio`, groups under a heading (`MenuGroup`) and submenus (a `Menu`
//! inside a menu), with `If`, `Else` and `For` expanded in place. Both ways a menu is drawn read them: the library's popup menu over the
//! window (here), and the pane's own list when the pane contains its popups
//! (`contain_menu.rs`).

use std::{cell::RefCell, collections::HashSet, rc::Rc};

use ui::{
    App, Context, WeakEntity, Window,
    component::menu::{PopupMenu, PopupMenuItem},
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::{Chain, Frame};

use crate::{
    ViewPane, style,
    widgets::{options, same_choice},
};

/// One line of a menu.
#[derive(Clone)]
pub(crate) enum Line {
    Item(Item),
    /// A `Menu` inside a menu: a row that opens its own lines.
    Sub(Sub),
    /// A `MenuGroup`: its heading, then its lines.
    Group(String, Vec<Line>),
    Rule,
}

/// The tags that are lines of a menu, not content: in a `ContextMenu` every other child is
/// the content its menu opens on.
pub(crate) const MENU_PARTS: [&str; 5] = ["MenuItem", "MenuRadio", "MenuGroup", "Divider", "Menu"];

/// One item of a menu: a `MenuItem`, or one choice of a `MenuRadio`.
#[derive(Clone)]
pub(crate) struct Item {
    /// The node whose actions run: the `MenuItem`, or the `MenuRadio`.
    pub id: NodeId,
    pub frame: Frame,
    pub label: String,
    pub icon: Option<String>,
    pub danger: bool,
    pub checked: bool,
    pub disabled: bool,
    /// The key hint, as a key name (`"ctrl+c"`).
    pub shortcut: Option<String>,
    /// The value a `MenuRadio` choice writes; None for a `MenuItem`.
    pub pick: Option<Value>,
}

#[derive(Clone)]
pub(crate) struct Sub {
    pub id: NodeId,
    pub frame: Frame,
    pub label: String,
    pub icon: Option<String>,
    pub disabled: bool,
    pub lines: Vec<Line>,
}

impl Item {
    /// Choose the item: a `MenuItem` runs its `onClick`; a radio choice writes its value and
    /// runs `onChange`, unless it was already the chosen one.
    pub fn run(&self, pane: &mut ViewPane, cx: &mut Context<ViewPane>) {
        let (id, f) = (self.id, &self.frame);
        match &self.pick {
            None => pane.fire(id, "onClick", f, Value::Null, cx),
            Some(v) => {
                if !same_choice(v, &pane.rt.eval(id, "bind", f)) {
                    let _ = pane.rt.write_bind(id, f, v.clone());
                    pane.fire(id, "onChange", f, v.clone(), cx);
                }
                cx.notify();
            }
        }
    }
}

impl ViewPane {
    /// The lines of a menu whose children are `ids`, `depth` menus deep (the outer menu is 1).
    pub(crate) fn lines(&mut self, ids: &[NodeId], frame: &Frame, depth: usize) -> Vec<Line> {
        let mut out = Vec::new();
        self.lines_into(ids, frame, depth, &mut out);
        out
    }

    fn lines_into(&mut self, ids: &[NodeId], frame: &Frame, depth: usize, out: &mut Vec<Line>) {
        let mut chain = Chain::default();
        for &id in ids {
            let Some(n) = self.rt.doc().node(id) else {
                continue;
            };
            let kids = n.children.clone();
            if let Some(shown) = self.rt.branch(id, frame, &mut chain) {
                if shown {
                    self.lines_into(&kids, frame, depth, out);
                }
                continue;
            }
            match n.tag.as_str() {
                "For" => {
                    for f in self.rt.for_frames(id, frame) {
                        self.lines_into(&kids, &f, depth, out);
                    }
                }
                "Divider" => out.push(Line::Rule),
                "MenuItem" => {
                    let label = self.s(id, "label", frame).unwrap_or_default();
                    self.note(id, frame, &label);
                    out.push(Line::Item(Item {
                        id,
                        frame: frame.clone(),
                        label,
                        icon: self.s(id, "icon", frame),
                        danger: self.s(id, "tone", frame).as_deref() == Some("danger"),
                        checked: self.flag(id, "checked", frame),
                        disabled: self.flag(id, "disabled", frame),
                        shortcut: self
                            .s(id, "shortcut", frame)
                            .and_then(|k| views_runtime::parse_key(&k)),
                        pick: None,
                    }));
                }
                "MenuRadio" => self.radio_lines(id, frame, out),
                "MenuGroup" => {
                    let label = self.s(id, "label", frame).unwrap_or_default();
                    self.note(id, frame, &label);
                    let lines = self.lines(&kids, frame, depth);
                    // A group with no items draws no heading either.
                    if !lines.is_empty() {
                        out.push(Line::Group(label, lines));
                    }
                }
                "Menu" if depth < views_catalog::MAX_MENU_DEPTH => {
                    let label = self.s(id, "label", frame).unwrap_or_default();
                    self.note(id, frame, &label);
                    let lines = self.lines(&kids, frame, depth + 1);
                    out.push(Line::Sub(Sub {
                        id,
                        frame: frame.clone(),
                        label,
                        icon: self.s(id, "icon", frame),
                        disabled: self.flag(id, "disabled", frame) || lines.is_empty(),
                        lines,
                    }));
                }
                _ => {}
            }
        }
    }

    /// The choices of a `MenuRadio`: one item per option, the bound one checked.
    fn radio_lines(&mut self, id: NodeId, frame: &Frame, out: &mut Vec<Line>) {
        let (labels, values) = options(&self.rt.eval(id, "options", frame));
        let cur = self.rt.eval(id, "bind", frame);
        let disabled = self.flag(id, "disabled", frame);
        let shown = values.iter().position(|v| same_choice(v, &cur));
        self.note(
            id,
            frame,
            shown.and_then(|i| labels.get(i)).map_or("", |l| l.as_str()),
        );
        for (label, v) in labels.into_iter().zip(values) {
            out.push(Line::Item(Item {
                id,
                frame: frame.clone(),
                label,
                icon: None,
                danger: false,
                checked: same_choice(&v, &cur),
                disabled,
                shortcut: None,
                pick: Some(v),
            }));
        }
    }
}

/// The key hints given to the library's menu, which keeps each as a `'static` text: one copy
/// of each distinct hint, and at most this many.
const MAX_HINTS: usize = 256;

thread_local! {
    static HINTS: RefCell<HashSet<&'static str>> = RefCell::new(HashSet::new());
}

/// `key` (a key name, `"ctrl+shift+s"`) as the library's keystroke text (`"ctrl-shift-s"`),
/// kept for the life of the program. None past [`MAX_HINTS`] distinct hints.
pub(crate) fn hint(key: &str) -> Option<&'static str> {
    let text = style::keystroke(key);
    HINTS.with(|h| {
        let mut h = h.borrow_mut();
        if let Some(k) = h.get(text.as_str()) {
            return Some(*k);
        }
        if h.len() >= MAX_HINTS {
            return None;
        }
        let k: &'static str = Box::leak(text.into_boxed_str());
        h.insert(k);
        Some(k)
    })
}

/// `lines` added to the library's popup `menu`: choosing an item runs it in `pane`.
pub(crate) fn fill(
    mut menu: PopupMenu,
    lines: &[Line],
    pane: &WeakEntity<ViewPane>,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    for line in lines {
        match line {
            Line::Rule => menu = menu.separator(),
            Line::Group(label, lines) => {
                menu = fill(menu.label(label.clone()), lines, pane, window, cx);
            }
            Line::Item(it) => {
                let mut item = PopupMenuItem::new(it.label.clone())
                    .checked(it.checked)
                    .disabled(it.disabled);
                if let Some(icon) = it.icon.as_deref().and_then(style::icon) {
                    item = item.icon(icon);
                }
                if let Some(k) = it.shortcut.as_deref().and_then(hint) {
                    item = item.shortcut(k);
                }
                if it.danger {
                    item = item.destructive();
                }
                let (pane, it) = (pane.clone(), it.clone());
                menu = menu.item(item.on_click(move |_, _, cx: &mut App| {
                    let _ = pane.update(cx, |pane, cx| it.run(pane, cx));
                }));
            }
            Line::Sub(sub) => {
                let icon = sub.icon.as_deref().and_then(style::icon);
                if sub.disabled {
                    let entity = PopupMenu::build(window, cx, |m, _, _| m);
                    let mut item = PopupMenuItem::submenu(sub.label.clone(), entity).disabled(true);
                    if let Some(icon) = icon {
                        item = item.icon(icon);
                    }
                    menu = menu.item(item);
                    continue;
                }
                let (pane, lines) = (pane.clone(), Rc::new(sub.lines.clone()));
                menu = menu.submenu_with_icon(
                    icon.map(ui::component::Icon::new),
                    sub.label.clone(),
                    window,
                    cx,
                    move |m, window, cx| fill(m, &lines, &pane, window, cx),
                );
            }
        }
    }
    menu
}
