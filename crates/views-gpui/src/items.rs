// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The items of a `For`: each fades in when it appears, with the theme's motion tokens (at
//! once while motion is reduced), and with `reorder` each is a box the reader drags to a new
//! place, or moves with alt and an arrow key while it has the focus.
//!
//! A fade never holds up input: only the opacity moves. Items in a row or a stack do not
//! fade, so their box takes no part in the row's layout.

use std::collections::HashMap;

use ui::{
    Animation, AnimationExt, AnyElement, App, AppContext, Context, EntityId, FocusHandle,
    InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{h_flex, v_flex},
    div,
};
use views_expr::Value;
use views_ir::{Kind, NodeId};
use views_runtime::{Frame, reorder_event};

use crate::{ViewPane, pane::StateKey, style};

/// The event a moved item runs.
pub(crate) const ON_REORDER: &str = "onReorder";
/// The longest text a dragged item shows by the pointer.
const GHOST_CHARS: usize = 60;

/// The focus of each item of a list the reader may reorder.
#[derive(Default)]
pub(crate) struct Items {
    focus: HashMap<StateKey, FocusHandle>,
}

/// An item being dragged: its list, its value and where it was.
#[derive(Clone)]
pub(crate) struct Dragged {
    pane: EntityId,
    list: StateKey,
    item: Value,
    from: usize,
}

/// What follows the pointer while an item is dragged: its text in a small box.
struct Ghost {
    label: SharedString,
}

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = style::tokens(cx);
        div()
            .px(style::step(2))
            .py(style::step(1))
            .border_1()
            .border_color(t.ring)
            .rounded(t.radius)
            .bg(t.background)
            .text_color(t.foreground)
            .text_sm()
            .cursor_grabbing()
            .child(self.label.clone())
    }
}

impl ViewPane {
    /// The elements of a `For`, in order, into `out`.
    pub(crate) fn for_into(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
        out: &mut Vec<(NodeId, AnyElement)>,
    ) {
        let Some(n) = self.rt.doc().node(id) else {
            return;
        };
        let kids = n.children.clone();
        let (frames, cut) = self.rt.for_items(id, frame);
        self.rows.note(id, frame, &frames);
        // A list in a disabled `Field` or `Form` is not reordered: it draws no grips.
        let reorder = self.flag(id, "reorder", frame) && !self.flag(id, "disabled", frame);
        // A row or a stack lays its children out itself: a box around each would move them.
        let first = kids
            .iter()
            .copied()
            .find(|k| (self.rt.doc().node(*k)).is_some_and(|k| k.kind == Kind::Element));
        let in_row = first.is_some_and(|k| self.in_a_row(k));
        let fade = !in_row && !cx.reduce_motion();
        let items = if reorder {
            let (rt, held) = (&self.rt, &mut self.items.focus);
            held.retain(|k, _| rt.doc().nodes.contains_key(&k.0));
            self.rt.eval(id, "each", frame)
        } else {
            Value::Null
        };
        let len = frames.len();
        if len == 0
            && let Some(empty) = self.s(id, "empty", frame)
        {
            self.note(id, frame, &empty);
            out.push((id, self.auto_empty(id, frame, empty, "inbox", cx)));
            return;
        }
        for (i, f) in frames.iter().enumerate() {
            let start = out.len();
            self.children_into(&kids, f, window, cx, out);
            if reorder {
                let els: Vec<AnyElement> = out.drain(start..).map(|(_, e)| e).collect();
                let item = match &items {
                    Value::List(l) => l.get(i).cloned().unwrap_or(Value::Null),
                    _ => Value::Null,
                };
                let el = self.grip(id, frame, f, i, len, item, els, in_row, cx);
                out.push((id, el));
            } else if fade {
                for (k, el) in out[start..].iter_mut() {
                    let e = std::mem::replace(el, div().into_any_element());
                    *el = self.faded(*k, f, e, cx);
                }
            }
        }
        // A list longer than the list limit says that it shows only part.
        if let Some(all) = cut {
            out.push((id, self.cut_note(id, frame, all, cx)));
        }
    }

    /// `el` in a box that fades in, from the theme's motion tokens, the first frame it is
    /// drawn.
    fn faded(&self, k: NodeId, f: &Frame, el: AnyElement, cx: &App) -> AnyElement {
        let time = style::enter_time(cx);
        v_flex()
            .child(el)
            .with_animation(self.eid_as("in", k, f), Animation::new(time), |e, d| {
                e.opacity(d)
            })
            .into_any_element()
    }

    /// One item of a list the reader may reorder: a box that can be dragged, dropped on and
    /// focused, around the item's elements.
    #[allow(clippy::too_many_arguments)]
    fn grip(
        &mut self,
        id: NodeId,
        list: &Frame,
        f: &Frame,
        at: usize,
        len: usize,
        item: Value,
        els: Vec<AnyElement>,
        in_row: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = style::tokens(cx);
        let key = self.key(id, f);
        let focus = (self.items.focus.entry(key))
            .or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone();
        let dragged = Dragged {
            pane: cx.entity_id(),
            list: self.key(id, list),
            item: item.clone(),
            from: at,
        };
        let label: SharedString = ghost_label(&item).into();
        let (on_drop, on_key) = (list.clone(), list.clone());
        let ring = t.ring;
        let body = if in_row { h_flex() } else { v_flex() };
        body.id(self.eid_as("grip", id, f))
            .test_support()
            .track_focus(&focus)
            .rounded(t.radius)
            .focus_visible(move |s| s.border_1().border_color(ring))
            .cursor_grab()
            .role(ui::Role::ListItem)
            .aria_label(format!("{label}, {} of {len}", at + 1))
            .on_drag(dragged, move |_, _, _, cx| {
                let label = label.clone();
                cx.new(|_| Ghost { label })
            })
            // The line shows where the item will go: above the item it is dropped on when it
            // comes from below, under it when it comes from above.
            .drag_over::<Dragged>(move |s, d, _, _| {
                let s = s.border_color(ring);
                if d.from < at {
                    s.border_b_2()
                } else {
                    s.border_t_2()
                }
            })
            .on_drop(cx.listener(move |pane, d: &Dragged, _, cx| {
                pane.drop_item(id, &on_drop, d, at, cx);
            }))
            .on_key_down(cx.listener(move |pane, ev: &KeyDownEvent, _, cx| {
                let k = &ev.keystroke;
                if !k.modifiers.alt || k.modifiers.control || k.modifiers.platform {
                    return;
                }
                let back = match (k.key.as_str(), in_row, style::rtl()) {
                    ("up", false, _) | ("left", true, false) | ("right", true, true) => true,
                    ("down", false, _) | ("right", true, false) | ("left", true, true) => false,
                    _ => return,
                };
                let to = if back {
                    at.checked_sub(1)
                } else {
                    Some(at + 1)
                };
                if let Some(to) = to.filter(|to| *to < len) {
                    pane.move_item(id, &on_key, &item, at, to, cx);
                    cx.stop_propagation();
                }
            }))
            .children(els)
            .into_any_element()
    }

    /// An item of list `id` was dropped on its item at place `to`.
    fn drop_item(
        &mut self,
        id: NodeId,
        list: &Frame,
        d: &Dragged,
        to: usize,
        cx: &mut Context<Self>,
    ) {
        // An item from another list, or another pane, has no place here.
        if d.pane != cx.entity_id() || d.list != self.key(id, list) {
            return;
        }
        self.move_item(id, list, &d.item, d.from, to, cx);
    }

    /// Move `item` of list `id` to place `to`, then run the list's `onReorder`.
    pub(crate) fn move_item(
        &mut self,
        id: NodeId,
        list: &Frame,
        item: &Value,
        from: usize,
        to: usize,
        cx: &mut Context<Self>,
    ) {
        match self.rt.reorder(id, list, item, from, to) {
            Ok(Some((from, to))) => {
                self.fire(
                    id,
                    ON_REORDER,
                    list,
                    reorder_event(item.clone(), from, to),
                    cx,
                );
            }
            Ok(None) => {}
            Err(e) => {
                self.rt.reorder_failed(id, &e);
                cx.notify();
            }
        }
    }
}

/// The text a dragged item shows: its own text, or its title, name or label, cut short.
fn ghost_label(item: &Value) -> String {
    let text = match item {
        Value::Map(m) => ["title", "name", "label"]
            .iter()
            .find_map(|k| m.get(*k).map(Value::to_text))
            .unwrap_or_else(|| item.to_text()),
        v => v.to_text(),
    };
    let mut t: String = text.chars().take(GHOST_CHARS).collect();
    if text.chars().count() > GHOST_CHARS {
        t.push('…');
    }
    t
}
