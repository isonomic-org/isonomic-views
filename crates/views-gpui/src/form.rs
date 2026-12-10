// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Form`: a column of fields with one submit and one reset. The runtime checks and resets
//! the fields; the pane remembers which form each field and button stands in, which fields
//! the reader changed and left (they say what is wrong before any submit), and the field a
//! stopped submit puts the focus in.

use std::collections::{HashMap, HashSet};

use ui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, component::v_flex, div};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{
    ViewPane,
    pane::{Slot, StateKey},
    style,
};

/// A form as the pane met it: its node and the frame it was drawn in.
pub(crate) type Met = (NodeId, Frame);

/// The form each field and button drawn in this frame stands in.
pub(crate) type FormOf = HashMap<StateKey, Met>;

/// What the pane keeps of the reader's way through its forms.
#[derive(Default)]
pub(crate) struct Visits {
    /// Each field of a form that has the focus, with what it was bound to when it took it.
    at_focus: HashMap<StateKey, Value>,
    /// The fields the reader changed and then left. They show a broken rule at once.
    left: HashSet<StateKey>,
    /// The field a stopped submit asked to focus, for the next frame.
    focus_next: Option<StateKey>,
}

impl Visits {
    /// Forget the fields `live` says are gone.
    pub(crate) fn retain(&mut self, live: impl Fn(&StateKey) -> bool) {
        self.at_focus.retain(|k, _| live(k));
        self.left.retain(|k| live(k));
    }
}

impl ViewPane {
    pub(crate) fn form_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        class: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.forms.push((id, frame.clone()));
        let kids = self.kids(id, frame, window, cx);
        self.forms.pop();
        let mut el = self
            .classed(v_flex().w_full().gap_3(), class, cx)
            .children(kids);
        // A submit stopped by the form itself, not by a field, says why under the fields.
        if let Some(note) = self.rt.form_note(id, frame) {
            let t = style::tokens(cx);
            el = el.child(div().text_sm().text_color(t.danger).child(note));
            self.form_notes.entry(id).or_insert(note);
        }
        el.into_any_element()
    }

    /// What the form `id` says under its fields now: the first of its instances that says
    /// something.
    pub fn form_note(&self, id: NodeId) -> Option<&'static str> {
        self.form_notes.get(&id).copied()
    }

    /// Remember the form around the node being drawn, if there is one. The content of a
    /// dialog or a popover is drawn with no form around it, as the runtime sees it.
    pub(crate) fn in_form(&mut self, id: NodeId, frame: &Frame) {
        if let Some(form) = self.forms.last().cloned() {
            self.form_of.insert(self.key(id, frame), form);
        }
    }

    /// What a field that breaks a rule says once a submit of its form was stopped, or once
    /// the reader changed it and left it.
    pub(crate) fn form_error(&self, id: NodeId, frame: &Frame) -> Option<String> {
        let key = self.key(id, frame);
        let (form, at) = self.form_of.get(&key)?;
        let told = self.rt.form_stopped(*form, at) || self.visits.left.contains(&key);
        if !told || self.flag(id, "disabled", frame) {
            return None;
        }
        self.rt.field_line(id, frame)
    }

    /// A field of a form took the focus (`on`), or is about to be changed by the reader, or
    /// lost the focus. Left with another value than it had when it took the focus, it shows
    /// what is wrong from now on.
    pub(crate) fn visited(&mut self, id: NodeId, frame: &Frame, on: bool) {
        let key = self.key(id, frame);
        if !self.form_of.contains_key(&key) {
            return;
        }
        let now = self.rt.eval(id, "bind", frame);
        if on {
            // The value it had before the reader's first change counts.
            self.visits.at_focus.entry(key).or_insert(now);
        } else if let Some(was) = self.visits.at_focus.remove(&key)
            && was != now
        {
            self.visits.left.insert(key);
        }
    }

    /// Whether the button `id` submits a form that waits for the request its submit
    /// started. Such a button is busy and takes no press.
    pub(crate) fn submit_pending(&self, id: NodeId, frame: &Frame) -> bool {
        self.s(id, "type", frame).as_deref() == Some("submit")
            && self
                .forms
                .last()
                .is_some_and(|(form, at)| self.rt.form_pending(*form, at))
    }

    /// Put the focus in the field a stopped submit asked for, once it is drawn. A field
    /// whose control takes no keyboard focus here is left as it is.
    pub(crate) fn focus_asked(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = self.visits.focus_next.take() else {
            return;
        };
        let handle = match self.held.get(&key).map(|h| &h.slot) {
            Some(Slot::Input(e) | Slot::Number(e)) => ui::Focusable::focus_handle(e.read(cx), cx),
            Some(Slot::Area(e)) => ui::Focusable::focus_handle(e.read(cx), cx),
            _ => return,
        };
        handle.focus(window, cx);
    }

    /// Submit the form around `id`. False when it stands in none.
    pub(crate) fn submit_form(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((form, at)) = self.form_of.get(&self.key(id, frame)).cloned() else {
            return false;
        };
        let effects = self.rt.submit(form, &at);
        if self.rt.form_stopped(form, &at)
            && let Some((first, f)) = self.rt.form_first_problem(form, &at)
        {
            self.visits.focus_next = Some(self.key(first, &f));
        }
        self.took(effects, cx);
        cx.notify();
        true
    }

    /// Reset the form around `id`. False when it stands in none.
    pub(crate) fn reset_form(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) -> bool {
        let Some((form, at)) = self.form_of.get(&self.key(id, frame)).cloned() else {
            return false;
        };
        let effects = self.rt.reset(form, &at);
        // The fields of the form were put back: none of them was left changed any more. A
        // field that has the focus forgets the value it had then, so leaving it untouched
        // says nothing; the reader's next change takes a fresh one.
        let of = &self.form_of;
        let ours = |k: &StateKey| {
            of.get(k)
                .is_some_and(|(n, f)| *n == form && f.inst == at.inst)
        };
        self.visits.left.retain(|k| !ours(k));
        self.visits.at_focus.retain(|k, _| !ours(k));
        self.took(effects, cx);
        cx.notify();
        true
    }

    /// Press the button `id` (its first instance; for tests and hosts). Every call runs the
    /// button's actions, also when no frame came between.
    pub fn press(&mut self, id: NodeId, cx: &mut Context<Self>) {
        self.pressed(id, &Frame::root(), cx);
    }

    /// A click of the reader on a button. A second click before the view has drawn again
    /// is on what the first one changed (the row it acted on may be gone): the reader presses
    /// what they see, so it is dropped. A press from the host (`press`) always runs.
    pub(crate) fn clicked(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) {
        if self.pressed.insert(self.key(id, frame)) {
            self.pressed(id, frame, cx);
        }
    }

    /// A press on a button: its own actions, then what its `type` asks of the form.
    pub(crate) fn pressed(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) {
        self.fire(id, "onClick", frame, views_expr::Value::Null, cx);
        match self.s(id, "type", frame).as_deref() {
            Some("submit") => {
                self.submit_form(id, frame, cx);
            }
            Some("reset") => {
                self.reset_form(id, frame, cx);
            }
            _ => {}
        }
    }
}
