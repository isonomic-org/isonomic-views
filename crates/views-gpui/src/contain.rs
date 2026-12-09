// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Contained overlays. A popup a view opens (a popover, a menu, a tooltip, the list of a
//! `Select`, a calendar, a dialog, a question, a notification) is drawn by the pane itself, in
//! a layer over its own content, placed inside the pane's bounds and clipped to them, so
//! nothing the view opens reaches past its box. This is the default: a host that wants
//! window-wide popups says so with
//! [`Host::contain_overlays`](views_runtime::Host::contain_overlays), and an app can still
//! contain such a pane with [`ViewPane::set_contained`].
//!
//! A popup is placed from where its opener was drawn in the last frame. When an opener or the
//! pane moves, the frame that sees it asks for another, which places the popup again.

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
};

use ui::{
    AnyElement, Bounds, Context, Div, Entity, FocusHandle, Hitbox, HitboxBehavior,
    InteractiveElement, IntoElement, KeyDownEvent, LongPressEvent, MouseButton, MouseDownEvent,
    ParentElement, Pixels, StatefulInteractiveElement, Styled, Subscription, Window, canvas,
    component::{calendar::CalendarState, time_field::TimeFieldState},
    div, px,
};
use views_runtime::{Ask, Tone};

use crate::{ViewPane, pane::StateKey, style};

/// What closes a popup, or what a row of a list does.
pub(crate) type Close = Rc<dyn Fn(&mut ViewPane, &mut Context<ViewPane>)>;

/// The most notifications a contained pane shows at once; a new one pushes out the oldest.
const MAX_NOTES: usize = 3;

/// What a contained pane keeps for its overlay layer.
#[derive(Default)]
pub(crate) struct Contain {
    /// Turned on by the app.
    pub on: bool,
    /// Required by the host, read once when the pane was made.
    pub required: bool,
    /// The pane's bounds in the window when it was last drawn.
    pane: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// Where each opener was drawn in the window, by its node and loop instance.
    anchors: Rc<RefCell<HashMap<StateKey, Bounds<Pixels>>>>,
    /// The popups to draw over the pane this frame, in order; a slot is taken before a popup's
    /// content is built, so one opened inside another is drawn above it.
    layer: Vec<Option<AnyElement>>,
    /// The open popups of the last frame drawn, outermost first: what closes each.
    pub stack: Vec<(Close, FocusHandle)>,
    /// The openers whose popup is open, so a move of one of them (or of the pane) asks for
    /// the frame that places it again; nothing else asks for frames.
    open: Rc<RefCell<HashSet<StateKey>>>,
    /// The focus of each popup and modal, by its opener.
    focus: HashMap<StateKey, FocusHandle>,
    /// The menu or list that is open.
    pub list: Option<StateKey>,
    /// The row of the open list the keys are on, and what each row does (None: no choice).
    pub active: usize,
    /// Where the open list is in the stack of open popups.
    pub list_depth: usize,
    pub rows: Vec<Option<(Close, bool)>>,
    /// The `Tooltip` under the pointer, and whether the last frame drew it.
    pub tip: Option<StateKey>,
    pub tip_shown: bool,
    /// The question of a `confirm` action waiting for its answer, and its focus.
    pub ask: Option<Ask>,
    ask_focus: Option<FocusHandle>,
    /// Notifications shown, oldest first.
    pub notes: Vec<(u64, String, Tone)>,
    pub note_seq: u64,
    /// The typed time field of each `TimePicker` in a contained pane.
    pub times: HashMap<StateKey, TimeHeld>,
    /// The calendar of each `DatePicker` in a contained pane.
    pub days: HashMap<StateKey, DayHeld>,
}

impl Contain {
    /// What a pane keeps, `required` by its host or not.
    pub fn new(required: bool) -> Self {
        Contain {
            required,
            ..Default::default()
        }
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
    /// Draw every popup the view opens inside the pane, placed and clipped to its bounds. A
    /// pane is contained unless its host returned `false` from
    /// [`Host::contain_overlays`](views_runtime::Host::contain_overlays) when it was made;
    /// `true` here contains such a pane too, and `false` takes back only the app's own `true`.
    pub fn set_contained(&mut self, on: bool, cx: &mut Context<Self>) {
        self.contain.on = on;
        cx.notify();
    }

    /// Whether the pane draws its popups inside its own bounds.
    pub fn contained(&self) -> bool {
        self.contain.on || self.contain.required
    }

    /// At the start of a frame.
    pub(crate) fn contain_begin(&mut self) {
        self.contain.layer.clear();
        self.contain.stack.clear();
        self.contain.open.borrow_mut().clear();
        self.contain.tip_shown = false;
        let doc = self.rt.doc();
        let gone = |k: &StateKey| doc.nodes.contains_key(&k.0);
        self.contain.times.retain(|k, _| gone(k));
        self.contain.days.retain(|k, _| gone(k));
        self.contain.focus.retain(|k, _| gone(k));
        self.contain.anchors.borrow_mut().retain(|k, _| gone(k));
    }

    /// The focus of the popup or modal opened from `key`.
    pub(crate) fn popup_focus(&mut self, key: &StateKey, cx: &mut Context<Self>) -> FocusHandle {
        self.contain
            .focus
            .entry(key.clone())
            .or_insert_with(|| cx.focus_handle())
            .clone()
    }

    /// `el`, noting where it is drawn so a popup can open beside it. Unchanged when the pane
    /// is not contained.
    pub(crate) fn anchored(&self, key: StateKey, el: AnyElement) -> AnyElement {
        if !self.contained() {
            return el;
        }
        let anchors = self.contain.anchors.clone();
        let open = self.contain.open.clone();
        div()
            .relative()
            .child(el)
            .child(
                canvas(
                    move |b, window, _| {
                        let old = anchors.borrow_mut().insert(key.clone(), b);
                        // A popup beside it was placed from the old bounds: place it again.
                        if old != Some(b) && open.borrow().contains(&key) {
                            window.request_animation_frame();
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

    /// A text field's right-click menu is placed by the window (or the system), so a contained
    /// pane turns it off; the field's keys (cut, copy, paste, select all) still work.
    pub(crate) fn menu_inside<S: MenuSwitch + 'static>(
        &self,
        state: &Entity<S>,
        cx: &mut Context<Self>,
    ) {
        let on = !self.contained();
        state.update(cx, |s, _| s.menu(on));
    }

    /// Where a popup beside the opener `key` goes; None until the opener and the pane have
    /// been drawn once (that frame asks for the next).
    pub(crate) fn place(&self, key: &StateKey) -> Option<Place> {
        let pane = self.contain.pane.get()?;
        let at = *self.contain.anchors.borrow().get(key)?;
        Some(Place {
            at: Bounds::new(at.origin - pane.origin, at.size),
            room: pane.size,
        })
    }

    /// The focus of the question of a `confirm` action.
    pub(crate) fn ask_focus(&mut self, cx: &mut Context<Self>) -> FocusHandle {
        self.contain
            .ask_focus
            .get_or_insert_with(|| cx.focus_handle())
            .clone()
    }

    /// The layer as built so far, leaving it empty.
    pub(crate) fn take_layer(&mut self) -> Vec<Option<AnyElement>> {
        std::mem::take(&mut self.contain.layer)
    }

    pub(crate) fn contain_layer_mut(&mut self) -> &mut Vec<Option<AnyElement>> {
        &mut self.contain.layer
    }

    /// Whether a dialog or a question covers the contained pane: the view's own keys wait.
    pub(crate) fn modal_open(&self) -> bool {
        self.contained() && (!self.dialogs.is_empty() || self.contain.ask.is_some())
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

    /// Note a popup open this frame, outermost first; its place in the stack.
    pub(crate) fn push_open(
        &mut self,
        key: &StateKey,
        close: Close,
        cx: &mut Context<Self>,
    ) -> usize {
        let focus = self.popup_focus(key, cx);
        self.contain.stack.push((close, focus));
        self.contain.open.borrow_mut().insert(key.clone());
        self.contain.stack.len() - 1
    }

    /// Note that the popup beside `key` (a tooltip) is drawn this frame.
    pub(crate) fn note_open(&self, key: &StateKey) {
        self.contain.open.borrow_mut().insert(key.clone());
    }

    /// After the popups from `depth` on closed: the focus goes to the popup they were opened
    /// from, else to the dialog on top, else to the pane.
    pub(crate) fn focus_back(&mut self, depth: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((_, f)) = depth.checked_sub(1).and_then(|d| self.contain.stack.get(d)) {
            f.clone().focus(window, cx);
        } else if let Some(d) = self.dialogs.last() {
            let key = (d.id, d.frame.inst.clone());
            self.popup_focus(&key, cx).focus(window, cx);
        } else {
            self.focus_pane(window, cx);
        }
    }

    /// Close the open popups from `from` on (all of them with 0), innermost first.
    pub(crate) fn close_from(&mut self, from: usize, cx: &mut Context<Self>) {
        let stack: Vec<Close> = self.contain.stack.iter().map(|(c, _)| c.clone()).collect();
        for close in stack.iter().skip(from).rev() {
            close(self, cx);
        }
        cx.notify();
    }

    /// Open a popup closed by `close`: its slot in the layer and its depth in the stack, taken
    /// before its content is built so a popup opened inside it lies above it.
    pub(crate) fn open_popup(
        &mut self,
        key: &StateKey,
        close: Close,
        cx: &mut Context<Self>,
    ) -> (usize, usize) {
        (self.layer_slot(), self.push_open(key, close, cx))
    }

    /// A popup open beside the opener `key`, at `depth` in the stack of open popups. A press
    /// inside it closes the popups opened from it; a press on the pane outside every popup
    /// closes them all, as does a press outside the pane; Escape closes the innermost.
    pub(crate) fn popup_at(
        &mut self,
        slot: usize,
        key: &StateKey,
        place: impl FnOnce(&Place) -> Div,
        body: AnyElement,
        (depth, role): (usize, ui::Role),
        cx: &mut Context<Self>,
    ) {
        let Some(p) = self.place(key) else {
            return;
        };
        let focus = self.popup_focus(key, cx);
        let list = self.contain.list.as_ref() == Some(key);
        let popup = place(&p)
            .id(ui::ElementId::Name(format!("contained-{key:?}").into()))
            .role(role)
            .track_focus(&focus)
            .occlude()
            .overflow_y_scroll()
            .capture_any_mouse_down(cx.listener(move |this, _, _, cx| {
                if this.contain.stack.len() > depth + 1 {
                    this.close_from(depth + 1, cx);
                }
            }))
            .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, window, cx| {
                if ev.keystroke.key == "escape" {
                    cx.stop_propagation();
                    this.close_from(depth, cx);
                    this.focus_back(depth, window, cx);
                } else if list && this.list_key(&ev.keystroke.key, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .child(body);
        let scrim = (depth == 0).then(|| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        this.close_from(0, cx);
                        this.focus_back(0, window, cx);
                    }),
                )
        });
        self.layer_put(
            slot,
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .children(scrim)
                .child(popup)
                .into_any_element(),
        );
    }

    /// Give the focus back to the pane.
    pub(crate) fn focus_pane(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(f) = &self.focus {
            f.focus(window, cx);
        }
    }

    /// The pane's root, with its overlay layer over it and everything clipped to its bounds
    /// when it is contained. Popups opened inside a dialog are drawn above that dialog.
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
        let open = self.contain.open.clone();
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                if !this.contain.stack.is_empty() {
                    this.close_from(0, cx);
                }
            }))
            .child(root)
            .child(
                canvas(
                    move |b, window, _| {
                        if pane.replace(Some(b)) != Some(b) && !open.borrow().is_empty() {
                            window.request_animation_frame();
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
            .child(touch_hold_back())
            .into_any_element()
    }

    /// A notification the host allowed, shown in the pane's corner.
    /// It goes by itself after the time the window's own notifications stay up.
    pub(crate) fn contained_note(&mut self, text: String, tone: Tone, cx: &mut Context<Self>) {
        self.contain.note_seq += 1;
        let n = self.contain.note_seq;
        self.contain.notes.push((n, text, tone));
        let over = self.contain.notes.len().saturating_sub(MAX_NOTES);
        self.contain.notes.drain(..over);
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(style::notification_time())
                .await;
            let _ = this.update(cx, |pane, cx| {
                pane.contain.notes.retain(|(m, ..)| *m != n);
                cx.notify();
            });
        })
        .detach();
    }

    /// Notifications shown in the pane and not yet closed. For tests.
    pub fn contained_notes_shown(&self) -> usize {
        self.contain.notes.len()
    }

    /// How many popups the last frame drew over the pane's content, a tooltip included (not
    /// counting dialogs, questions and notifications). For tests.
    pub fn contained_popups(&self) -> usize {
        self.contain.stack.len() + usize::from(self.contain.tip_shown)
    }
}

/// Over everything the pane draws: a touch selection is held back inside the pane, since its
/// handles and edit menu would be placed by the window, outside it. A long press, and a touch
/// double tap, on the pane goes no further than this layer; the press is not claimed, so a slow
/// tap still taps and a rest-then-drag still scrolls. A press on the host's own UI over the
/// pane does not reach the pane's hitbox and is left alone.
fn touch_hold_back() -> AnyElement {
    canvas(
        |b, window, _| window.insert_hitbox(b, HitboxBehavior::Normal),
        |_, hitbox: Hitbox, window, _| {
            let over = hitbox.clone();
            window.on_mouse_event(move |e: &LongPressEvent, phase, window, cx| {
                if phase.capture() && e.phase == ui::TouchPhase::Started && over.is_hovered(window)
                {
                    cx.stop_propagation();
                }
            });
            window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                if phase.capture()
                    && e.click_count >= 2
                    && ui::base::GlobalState::is_touch_press(cx)
                    && hitbox.is_hovered(window)
                {
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}
