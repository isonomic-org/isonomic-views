// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Contained overlays. By default a popup a view opens (a popover, a menu, a tooltip, the list
//! of a `Select`, a dialog, a question, a notification) is drawn over the whole window. When
//! the pane is contained (the app turned it on with [`ViewPane::set_contained`], or the host
//! requires it with [`Host::contain_overlays`](views_runtime::Host::contain_overlays)) the
//! pane draws every one of them itself, in a layer over its own content: placed inside the
//! pane's bounds and clipped to them, so nothing the view opens reaches past its box.
//!
//! The layer is laid out over the pane, so a popup is placed from where its opener was drawn
//! in the last frame; the first frame after a move draws again with the new place.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use ui::{
    AnyElement, Bounds, Context, Div, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Pixels, StatefulInteractiveElement, Styled, Window, canvas, div, px,
};
use ui::{
    Entity, Subscription,
    component::{calendar::CalendarState, time_field::TimeFieldState},
};
use views_runtime::{Ask, Tone};

use crate::{ViewPane, pane::StateKey, style};

/// What closes a popup.
pub(crate) type Close = Rc<dyn Fn(&mut ViewPane, &mut Context<ViewPane>)>;

/// The most notifications a contained pane shows at once; a new one pushes out the oldest.
const MAX_NOTES: usize = 3;

/// What a contained pane keeps for its overlay layer.
#[derive(Default)]
pub(crate) struct Contain {
    /// Turned on by the app.
    pub on: bool,
    /// The pane's bounds in the window when it was last drawn.
    pane: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// Where each opener was drawn in the window, by its node and loop instance.
    anchors: Rc<RefCell<HashMap<StateKey, Bounds<Pixels>>>>,
    /// The popups to draw over the pane this frame, in order; a slot is taken before a popup's
    /// content is built, so one opened inside another is drawn above it.
    layer: Vec<Option<AnyElement>>,
    /// The menu or `Select` list that is open.
    pub list: Option<StateKey>,
    /// The `Tooltip` under the pointer.
    pub tip: Option<StateKey>,
    /// The question of a `confirm` action waiting for its answer.
    pub ask: Option<Ask>,
    /// Notifications shown, oldest first.
    pub notes: Vec<(u64, String, Tone)>,
    pub note_seq: u64,
    /// The typed time field of each `TimePicker` in a contained pane.
    pub times: HashMap<StateKey, TimeHeld>,
    /// The calendar of each `DatePicker` in a contained pane.
    pub days: HashMap<StateKey, DayHeld>,
}

/// A text field whose right-click menu can be turned off.
pub(crate) trait MenuSwitch {
    fn menu(&mut self, on: bool);
}

impl MenuSwitch for ui::component::input::InputState {
    fn menu(&mut self, on: bool) {
        self.set_context_menu_enabled(on);
    }
}

impl MenuSwitch for ui::component::input::TextareaState {
    fn menu(&mut self, on: bool) {
        self.set_context_menu_enabled(on);
    }
}

/// A contained `TimePicker`: its field, whether it shows the 12-hour clock, and what it hears.
pub(crate) struct TimeHeld {
    pub field: Entity<TimeFieldState>,
    pub twelve: bool,
    pub _sub: Subscription,
}

/// A contained `DatePicker`: its calendar, the time field of one with a time, how it takes its
/// value, its earliest and latest day, and what it hears.
pub(crate) struct DayHeld {
    pub calendar: Entity<CalendarState>,
    pub time: Option<Entity<TimeFieldState>>,
    pub mode: crate::dates::Mode,
    pub bounds: crate::dates::Bounds,
    pub _subs: Vec<Subscription>,
}

/// Where a popup goes, in the pane's own coordinates.
pub(crate) struct Place {
    /// Next to the opener: its bounds relative to the pane.
    pub at: Bounds<Pixels>,
    /// The pane's size.
    pub room: ui::Size<Pixels>,
}

impl Place {
    /// A box for a popup of about `width` (None: as wide as it needs, at least the opener):
    /// below the opener, or above it when there is more room there (`above` prefers above),
    /// its start edge at the opener's start (`end`: its end edge at the opener's end), moved in
    /// to keep a margin from the pane's edges, never wider or taller than the room left.
    pub fn popup(&self, width: Option<Pixels>, end: bool, above: bool) -> Div {
        let m = style::step(1);
        let gap = style::step(1);
        let (w, h) = (self.room.width, self.room.height);
        let at = self.at;
        let mut d = div().absolute();
        let max_w = (w - m * 2.).max(px(0.));
        d = match width {
            Some(want) => {
                let want = want.min(max_w);
                let start = if end { at.right() - want } else { at.left() };
                let left = start.min(w - m - want).max(m);
                d.left(left).w(want)
            }
            None => {
                let d = d.min_w(at.size.width.min(max_w));
                if end || at.left() + at.size.width / 2. > w / 2. {
                    let right = (w - at.right()).max(m);
                    d.right(right).max_w((w - right - m).max(px(0.)))
                } else {
                    let left = at.left().max(m);
                    d.left(left).max_w((w - left - m).max(px(0.)))
                }
            }
        };
        let below = (h - at.bottom() - gap - m).max(px(0.));
        let over = (at.top() - gap - m).max(px(0.));
        if (above && over >= below / 2.) || (!above && over > below) {
            d.bottom((h - at.top() + gap).min(h - m)).max_h(over)
        } else {
            d.top((at.bottom() + gap).max(m)).max_h(below)
        }
    }
}

impl ViewPane {
    /// Draw every popup the view opens inside the pane, placed and clipped to its bounds, or
    /// over the window as the library does (the default). A host that requires it
    /// ([`Host::contain_overlays`](views_runtime::Host::contain_overlays)) keeps it on, and
    /// `false` here does not turn it off.
    pub fn set_contained(&mut self, on: bool, cx: &mut Context<Self>) {
        self.contain.on = on;
        cx.notify();
    }

    /// Whether the pane draws its popups inside its own bounds.
    pub fn contained(&self) -> bool {
        self.contain.on || self.rt.host().contain_overlays()
    }

    /// At the start of a frame.
    pub(crate) fn contain_begin(&mut self) {
        self.contain.layer.clear();
        let doc = self.rt.doc();
        self.contain
            .times
            .retain(|k, _| doc.nodes.contains_key(&k.0));
        self.contain
            .days
            .retain(|k, _| doc.nodes.contains_key(&k.0));
    }

    /// `el`, noting where it is drawn so a popup can open beside it. Unchanged when the pane
    /// is not contained.
    pub(crate) fn anchored(&self, key: StateKey, el: AnyElement) -> AnyElement {
        if !self.contained() {
            return el;
        }
        let anchors = self.contain.anchors.clone();
        div()
            .relative()
            .child(el)
            .child(
                canvas(
                    move |b, window, _| {
                        let old = anchors.borrow_mut().insert(key.clone(), b);
                        if old != Some(b) {
                            window.refresh();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .into_any_element()
    }

    /// A text field's right-click menu is placed by the window, so a contained pane turns it
    /// off; the field's keys (cut, copy, paste, select all) still work.
    pub(crate) fn menu_inside<S: MenuSwitch + 'static>(
        &self,
        state: &Entity<S>,
        cx: &mut Context<Self>,
    ) {
        let on = !self.contained();
        state.update(cx, |s, _| s.menu(on));
    }

    /// Where a popup beside the opener `key` goes; None until the opener and the pane have
    /// been drawn once.
    pub(crate) fn place(&self, key: &StateKey) -> Option<Place> {
        let pane = self.contain.pane.get()?;
        let at = *self.contain.anchors.borrow().get(key)?;
        Some(Place {
            at: Bounds::new(at.origin - pane.origin, at.size),
            room: pane.size,
        })
    }

    /// Take a place in the layer for a popup whose content is built next.
    pub(crate) fn layer_slot(&mut self) -> usize {
        self.contain.layer.push(None);
        self.contain.layer.len() - 1
    }

    pub(crate) fn layer_put(&mut self, slot: usize, el: AnyElement) {
        if let Some(s) = self.contain.layer.get_mut(slot) {
            *s = Some(el);
        }
    }

    /// A popup's surface, in the view's tokens.
    pub(crate) fn surface(&self, cx: &Context<Self>) -> Div {
        let t = style::tokens(cx);
        div()
            .bg(t.background)
            .text_color(t.foreground)
            .border_1()
            .border_color(t.border)
            .rounded(t.radius)
            .shadow_md()
    }

    /// A popup open beside the opener `key`: a press anywhere else closes it with `close`.
    pub(crate) fn popup_at(
        &mut self,
        slot: usize,
        key: &StateKey,
        place: impl FnOnce(&Place) -> Div,
        body: AnyElement,
        close: Close,
        cx: &mut Context<Self>,
    ) {
        let Some(p) = self.place(key) else {
            cx.notify();
            return;
        };
        let (shut, shut_out) = (close.clone(), close);
        let popup = place(&p)
            .id(ui::ElementId::Name(format!("contained-{key:?}").into()))
            .occlude()
            .overflow_y_scroll()
            .on_mouse_down_out(cx.listener(move |this, _, _, cx| shut_out(this, cx)))
            .child(body);
        let scrim = div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| shut(this, cx)),
            );
        self.layer_put(
            slot,
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .child(scrim)
                .child(popup)
                .into_any_element(),
        );
    }

    /// The pane's root, with its overlay layer over it and everything clipped to its bounds
    /// when it is contained.
    pub(crate) fn contain_root(
        &mut self,
        root: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !self.contained() {
            return root;
        }
        let mut layer: Vec<AnyElement> = std::mem::take(&mut self.contain.layer)
            .into_iter()
            .flatten()
            .collect();
        layer.extend(self.contained_dialogs(window, cx));
        layer.extend(self.contained_ask(cx));
        layer.extend(self.contained_notes(cx));
        let pane = self.contain.pane.clone();
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .child(root)
            .child(
                canvas(
                    move |b, window, _| {
                        if pane.replace(Some(b)) != Some(b) {
                            window.refresh();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .children(layer)
            .into_any_element()
    }

    /// A notification the host allowed, shown in the pane's corner.
    pub(crate) fn contained_note(&mut self, text: String, tone: Tone) {
        self.contain.note_seq += 1;
        self.contain.notes.push((self.contain.note_seq, text, tone));
        let over = self.contain.notes.len().saturating_sub(MAX_NOTES);
        self.contain.notes.drain(..over);
    }

    /// Notifications shown in the pane and not yet closed. For tests.
    pub fn contained_notes_shown(&self) -> usize {
        self.contain.notes.len()
    }
}
