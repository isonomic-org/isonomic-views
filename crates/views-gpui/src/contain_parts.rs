// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The popups a contained pane draws itself (see `contain.rs`): `Popover`, `Tooltip`, and the
//! lists of `Menu` and `Select`, which take the keys: Up and Down (Home, End) move along the
//! rows, Enter or Space chooses, Escape closes. A list with a search field (see
//! `contain_search.rs`) leaves Space, Home and End to the field, and takes Enter also when
//! the search left nothing.

use std::rc::Rc;

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{Disableable, Icon, button::Button, h_flex, v_flex},
    div,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{
    ViewPane,
    contain::Close,
    pane::StateKey,
    style,
    widgets::{options, same_choice},
};

/// One row of a list popup.
#[derive(Default)]
pub(crate) struct Row {
    pub label: String,
    pub checked: bool,
    pub icon: Option<String>,
    pub danger: bool,
    pub disabled: bool,
    /// A press keeps the list open (a choice of several).
    pub stay: bool,
    /// A line between rows, not a row.
    pub rule: bool,
    /// What choosing it does.
    pub act: Option<Close>,
    /// A menu row's key hint, as a key name.
    pub shortcut: Option<String>,
    /// One choice of a `MenuRadio`.
    pub radio: bool,
    /// A row that opens a submenu: whether it is open.
    pub sub: Option<bool>,
    /// How many submenus deep the row stands.
    pub level: u8,
    /// The heading of a group of menu rows, not a row that can be chosen.
    pub heading: bool,
    /// The groups the row stands in, the outermost first: the index of each group's heading
    /// row.
    pub groups: Vec<usize>,
}

/// The row the keys start on: unset until the list is drawn.
pub(crate) const UNSET: usize = usize::MAX;

impl ViewPane {
    fn end_aligned(&self, id: NodeId, frame: &Frame) -> bool {
        self.s(id, "align", frame).as_deref() == Some("end")
    }

    /// A `Popover` in a contained pane. Opening it moves the focus into it.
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
        let (f, k) = (frame.clone(), key.clone());
        let opener = opener.on_click(cx.listener(move |this, _, window, cx| {
            this.popover_set(id, &f, !open, cx);
            if !open {
                this.popup_focus(&k, cx).focus(window, cx);
            }
        }));
        let mut el = self.anchored(key.clone(), opener.into_any_element());
        if open {
            self.popovers_met.insert(key.clone());
            let f = frame.clone();
            let close: Close = Rc::new(move |this, cx| this.popover_set(id, &f, false, cx));
            let (slot, depth) = self.open_popup(&key, close, cx);
            // Its button gone out of sight: it closes, with what was opened from it. The focus
            // moves only if it was inside.
            let k = key.clone();
            let hidden: crate::sight::Hidden = Rc::new(move |this, window, cx| {
                let inside = this.popup_focus(&k, cx).contains_focused(window, cx);
                this.close_from(depth, cx);
                if inside {
                    this.focus_back(depth, window, cx);
                }
            });
            el = self.watch_sight(key.clone(), el, hidden, cx);
            let body = self.popover_body(id, frame, window, cx);
            let width = match self.s(id, "width", frame).as_deref() {
                Some("sm") => style::size(56),
                Some("lg") => style::size(96),
                _ => style::size(72),
            } + style::step(3) * 2.;
            let end = self.end_aligned(id, frame);
            let body = self.surface(cx).p_3().child(body).into_any_element();
            self.popup_at(
                slot,
                &key,
                |p| p.popup(Some(width), end, false),
                body,
                (depth, Role::Dialog),
                cx,
            );
        }
        el
    }

    pub(crate) fn list_close() -> Close {
        Rc::new(|this, cx| {
            this.contain.list = None;
            this.contain.search = None;
            this.contain.subs.open.clear();
            cx.notify();
        })
    }

    /// Open or close the list of the opener `key`; an opened list takes the focus.
    pub(crate) fn list_toggle(
        &mut self,
        key: &StateKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let open = self.contain.list.as_ref() == Some(key);
        self.contain.list = (!open).then(|| key.clone());
        self.contain.active = UNSET;
        self.contain.rows.clear();
        self.contain.search = None;
        self.contain.subs.open.clear();
        self.contain.subs.rows.clear();
        if !open {
            self.popup_focus(key, cx).focus(window, cx);
        }
        cx.notify();
    }

    /// Choose row `n` of the open list.
    fn choose(&mut self, n: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Some((act, stay))) = self.contain.rows.get(n).cloned() else {
            return;
        };
        self.contain.active = n;
        if !stay {
            self.contain.list = None;
            self.contain.subs.open.clear();
        }
        act(self, cx);
        if !stay {
            // The choice may have closed the popup the list was opened from: the focus goes
            // back once the next frame shows what is still open.
            let depth = self.contain.list_depth;
            // The button that opened it, when it takes the focus back.
            let opener = self.contain.openers.back.clone();
            cx.on_next_frame(window, move |_, window, cx| {
                // That frame is drawn after this request; the one after it has the stack.
                cx.on_next_frame(window, move |this, window, cx| {
                    let parent_open = depth > 0 && this.contain.stack.len() >= depth;
                    match opener.filter(|_| !parent_open) {
                        Some(f) => f.focus(window, cx),
                        None => this.focus_back(if parent_open { depth } else { 0 }, window, cx),
                    }
                });
            });
        }
        cx.notify();
    }

    /// A key on the open list. True when it was the list's.
    pub(crate) fn list_key(
        &mut self,
        stroke: &ui::Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = stroke.key.as_str();
        let search = self.contain.search.is_some();
        if search && matches!(key, "space" | "home" | "end") {
            return false;
        }
        let rows = &self.contain.rows;
        let can: Vec<usize> = (0..rows.len()).filter(|i| rows[*i].is_some()).collect();
        if can.is_empty() {
            // With a search that left nothing, Enter picks nothing and goes no further.
            return search && key == "enter";
        }
        if matches!(key, "left" | "right") {
            return self.sub_key(key, cx);
        }
        let at = can.iter().position(|i| *i == self.contain.active);
        let to = match key {
            "down" => at.map_or(0, |a| (a + 1).min(can.len() - 1)),
            "up" => at.map_or(0, |a| a.saturating_sub(1)),
            "home" => 0,
            "end" => can.len() - 1,
            "enter" | "space" => {
                if let Some(a) = at {
                    self.choose(can[a], window, cx);
                }
                return true;
            }
            _ => match self.typed_row(stroke, &can, at) {
                Some(to) => to,
                None => return false,
            },
        };
        self.contain.active = can[to];
        cx.notify();
        true
    }

    /// A letter or digit typed on a list without a search field: the next row (of `can`,
    /// after `at`, going round) whose label starts with it, in any case.
    fn typed_row(&self, stroke: &ui::Keystroke, can: &[usize], at: Option<usize>) -> Option<usize> {
        let m = stroke.modifiers;
        if self.contain.search.is_some() || m.control || m.alt || m.platform {
            return None;
        }
        let typed = stroke.key_char.as_deref().unwrap_or(&stroke.key);
        let mut chars = typed.chars();
        let (Some(c), None) = (chars.next(), chars.next()) else {
            return None;
        };
        if !c.is_alphanumeric() {
            return None;
        }
        let starts = |i: &usize| {
            let label = self.contain.labels.get(can[*i]).map(String::as_str);
            label
                .and_then(|l| l.trim_start().chars().next())
                .is_some_and(|f| f.to_lowercase().eq(c.to_lowercase()))
        };
        let from = at.map_or(0, |a| a + 1);
        (0..can.len())
            .map(|n| (from + n) % can.len())
            .find(|i| starts(i))
    }

    /// The open list of the opener `key`: its rows in a popup, `role` a menu or a list box,
    /// under `head` (a search field) when there is one.
    pub(crate) fn list_popup(
        &mut self,
        key: &StateKey,
        (role, head): (Role, Option<AnyElement>),
        rows: Vec<Row>,
        end: bool,
        cx: &mut Context<Self>,
    ) {
        let (slot, depth) = self.open_popup(key, Self::list_close(), cx);
        self.contain.list_depth = depth;
        self.contain.labels = rows.iter().map(|r| r.label.clone()).collect();
        self.contain.rows = rows
            .iter()
            .map(|r| {
                let act = r.act.clone().filter(|_| !r.disabled && !r.rule)?;
                Some((act, r.stay))
            })
            .collect();
        if self
            .contain
            .rows
            .get(self.contain.active)
            .is_none_or(Option::is_none)
        {
            // A search starts on the first option it left, not on a chosen one.
            let searching = self.searching(cx);
            let first = |want: bool| {
                (0..rows.len())
                    .find(|i| self.contain.rows[*i].is_some() && (!want || rows[*i].checked))
            };
            let chosen = first(true).filter(|_| !searching);
            self.contain.active = chosen.or_else(|| first(false)).unwrap_or(UNSET);
        }
        let t = style::tokens(cx);
        let item = if role == Role::Menu {
            Role::MenuItem
        } else {
            Role::ListBoxOption
        };
        let groups: Vec<(Vec<usize>, String)> = rows
            .iter()
            .map(|r| (r.groups.clone(), r.label.clone()))
            .collect();
        let els: Vec<AnyElement> = rows
            .into_iter()
            .enumerate()
            .map(|(n, r)| {
                if r.heading {
                    return div()
                        .pl(style::step(2) + style::step(4) * f32::from(r.level))
                        .pr_2()
                        .pt_1()
                        .text_xs()
                        .font_weight(ui::FontWeight::MEDIUM)
                        .text_color(t.muted_foreground)
                        .child(r.label)
                        .into_any_element();
                }
                if r.rule {
                    return div()
                        .my_1()
                        .h(style::hairline())
                        .bg(t.border)
                        .into_any_element();
                }
                let mark = div().w(style::step(4)).children(
                    r.checked
                        .then(|| style::icon("check").map(Icon::new))
                        .flatten(),
                );
                let active = n == self.contain.active;
                let mut row = h_flex()
                    .id(ui::ElementId::Name(
                        format!("contained-row-{key:?}-{n}").into(),
                    ))
                    .test_support()
                    .role(item)
                    .aria_label(r.label.clone())
                    .aria_selected(r.checked)
                    .w_full()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .rounded(t.radius)
                    .text_sm()
                    .child(mark)
                    .children(r.icon.as_deref().and_then(style::icon).map(Icon::new))
                    .child(r.label.clone());
                if r.danger {
                    row = row.text_color(t.danger);
                }
                if r.disabled {
                    row = row.text_color(t.muted_foreground);
                } else {
                    if active {
                        row = row.bg(t.accent).aria_active_descendant();
                    }
                    row = row
                        .cursor_pointer()
                        .hover(move |s| s.bg(t.accent))
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.choose(n, window, cx)),
                        );
                }
                if role == Role::Menu {
                    return self.menu_row(row, &r);
                }
                row.into_any_element()
            })
            .collect();
        let body = self
            .surface(cx)
            .p_1()
            .children(head)
            .child(v_flex().children(grouped(key, groups, els)))
            .into_any_element();
        self.popup_at(
            slot,
            key,
            |p| p.popup(None, end, false),
            body,
            (depth, role),
            cx,
        );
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
            .on_click(cx.listener(move |this, _, w, cx| this.list_toggle(&k, w, cx)));
        if let Some(name) = self.name(id, frame) {
            opener = opener.accessibility_label(name);
        }
        let opener = self.ringed_opener(id, frame, opener.into_any_element(), cx);
        let el = self.anchored(key.clone(), opener);
        if disabled || self.contain.list.as_ref() != Some(&key) {
            return el;
        }
        let rows = labels
            .into_iter()
            .zip(values)
            .enumerate()
            .map(|(n, (label, v))| {
                let f = frame.clone();
                Row {
                    label,
                    checked: sel == Some(n),
                    act: Some(Rc::new(
                        move |this: &mut ViewPane, cx: &mut Context<ViewPane>| {
                            // Choosing the option already chosen changes nothing.
                            if !same_choice(&v, &this.rt.eval(id, "bind", &f)) {
                                let _ = this.rt.write_bind(id, &f, v.clone());
                                this.fire(id, "onChange", &f, v.clone(), cx);
                            }
                        },
                    )),
                    ..Row::default()
                }
            })
            .collect();
        self.list_popup(&key, (Role::ListBox, None), rows, false, cx);
        el
    }
}

/// `els`, the rows of a list, with the rows of each menu group inside one element that is a
/// group named by its heading; a group inside another stands inside its element. `groups`
/// gives, for each row, its groups (the indexes of their heading rows, the outermost first)
/// and its label.
fn grouped(
    key: &StateKey,
    groups: Vec<(Vec<usize>, String)>,
    els: Vec<AnyElement>,
) -> Vec<AnyElement> {
    let group_el = |g: usize, kids: Vec<AnyElement>| {
        let name = groups.get(g).map(|(_, l)| l.clone()).unwrap_or_default();
        v_flex()
            .id(ui::ElementId::Name(
                format!("contained-group-{key:?}-{g}").into(),
            ))
            .test_support()
            .role(Role::Group)
            .aria_label(name)
            .children(kids)
            .into_any_element()
    };
    // The groups open now, the outermost first, each with the elements gathered in it.
    let mut open: Vec<(usize, Vec<AnyElement>)> = Vec::new();
    let mut out = Vec::new();
    let close = |open: &mut Vec<(usize, Vec<AnyElement>)>, out: &mut Vec<AnyElement>| {
        if let Some((g, kids)) = open.pop() {
            let el = group_el(g, kids);
            match open.last_mut() {
                Some((_, outer)) => outer.push(el),
                None => out.push(el),
            }
        }
    };
    for ((path, _), el) in groups.iter().zip(els) {
        // Close the groups this row is not in, then open the ones it is newly in.
        let same = open
            .iter()
            .zip(path)
            .take_while(|((g, _), p)| g == *p)
            .count();
        while open.len() > same {
            close(&mut open, &mut out);
        }
        for g in &path[same..] {
            open.push((*g, Vec::new()));
        }
        match open.last_mut() {
            Some((_, kids)) => kids.push(el),
            None => out.push(el),
        }
    }
    while !open.is_empty() {
        close(&mut open, &mut out);
    }
    out
}
