// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a view shows outside its own box: notifications in the window's corner and the
//! question of a `confirm` action in a dialog over the window. The host allowed each one.

use std::{cell::Cell, rc::Rc};

use ui::{
    App, Context, WeakEntity, Window,
    component::{
        WindowExt,
        button::ButtonVariant,
        notification::{Notification, NotificationType},
    },
};
use views_runtime::{Ask, Effect, Tone};

use crate::ViewPane;

/// What a view says after a copy.
pub const COPIED: &str = "Copied to the clipboard";

/// The longest notification, in characters, that is set as a title.
const SHORT: usize = 48;

impl ViewPane {
    /// The host's answer to a request it took for later (`Reply::Later`): the runtime stores
    /// it, the actions that waited run, and the view is drawn again.
    pub fn settle(
        &mut self,
        ticket: u64,
        answer: Result<views_expr::Value, views_runtime::HostError>,
        cx: &mut Context<Self>,
    ) {
        let effects = self.rt.settle(ticket, answer);
        self.took(effects, cx);
        cx.notify();
    }

    /// Tell the app what the actions did, and keep the effects that need the window; the
    /// next frame shows them.
    pub(crate) fn took(&mut self, effects: Vec<Effect>, cx: &mut Context<Self>) {
        if !effects.is_empty() {
            cx.emit(crate::ViewEvent::Acted(effects.clone()));
        }
        // The focus moves once the frame has drawn its target (see `keep_focus.rs`).
        if let Some(node) = effects.iter().rev().find_map(|e| match e {
            Effect::Focus { node, .. } => Some(*node),
            _ => None,
        }) {
            self.stops.aim = Some(node);
        }
        // What either names is brought into sight once it is laid out (see `reveal.rs`).
        if let Some(node) = effects.iter().rev().find_map(|e| match e {
            Effect::Focus { node, .. } | Effect::Scroll { node, .. } => Some(*node),
            _ => None,
        }) {
            self.stops.reveal = Some(node);
        }
        for e in effects {
            match e {
                // The host allowed the copy: the text goes on the clipboard, and a short
                // notification, which a screen reader announces, says it did.
                Effect::Copy { text } => {
                    cx.write_to_clipboard(ui::ClipboardItem::new_string(text));
                    self.outbox.push(Effect::Notify {
                        text: COPIED.into(),
                        tone: Tone::Success,
                    });
                }
                Effect::Notify { .. } | Effect::Confirm(_) => self.outbox.push(e),
                _ => {}
            }
        }
    }

    /// Notifications shown and questions asked so far. For tests and the report.
    #[doc(hidden)]
    pub fn overlay_counts(&self) -> (u64, u64) {
        self.overlays
    }

    /// Show what the last actions asked for. Runs after the frame, when the window is free.
    pub(crate) fn show_overlays(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A question whose dialog was closed from outside counts as declined.
        if self.contained() {
            for effect in std::mem::take(&mut self.outbox) {
                match effect {
                    Effect::Notify { text, tone } => {
                        self.overlays.0 += 1;
                        let (shown, run) = self.note_run(&text, tone, cx);
                        self.contained_note(shown, tone, run, cx);
                    }
                    Effect::Confirm(ask) => {
                        self.overlays.1 += 1;
                        self.asked = true;
                        // A danger question starts on Cancel, so Enter does not destroy.
                        let f = match ask.tone {
                            Tone::Danger => self
                                .contain
                                .ask_cancel
                                .get_or_insert_with(|| cx.focus_handle())
                                .clone(),
                            _ => self.ask_focus(cx),
                        };
                        self.contain.ask = Some(ask);
                        f.focus(window, cx);
                    }
                    _ => {}
                }
            }
            return;
        }
        if self.asked && self.outbox.is_empty() && self.rt.asking().is_some() {
            let pane = cx.entity().downgrade();
            window.defer(cx, move |window, cx| {
                if !window.has_active_dialog(cx) {
                    answer(&pane, false, cx);
                }
            });
        }
        // A toast that is up when the window narrows narrows with it.
        if self.fit.is_none() {
            self.fit = Some(cx.observe_window_bounds(window, |_, window, cx| {
                crate::style::fit_notifications(window, cx)
            }));
        }
        if self.outbox.is_empty() {
            return;
        }
        let pane = cx.entity().downgrade();
        for effect in std::mem::take(&mut self.outbox) {
            match effect {
                Effect::Notify { text, tone } => {
                    self.overlays.0 += 1;
                    let (text, run) = self.note_run(&text, tone, cx);
                    window.defer(cx, move |window, cx| {
                        let kind = match tone {
                            Tone::Success => NotificationType::Success,
                            Tone::Warning => NotificationType::Warning,
                            Tone::Danger => NotificationType::Error,
                            // Deliberate fallback for a variant a later release may add.
                            _ => NotificationType::Info,
                        };
                        // A few words read as a title; a sentence wraps as body text.
                        let note = if text.chars().count() <= SHORT {
                            Notification::new().title(text)
                        } else {
                            Notification::new().message(text)
                        };
                        // The same text again replaces the one shown: it has the same id.
                        let note = note.id1::<ViewPane>(ui::ElementId::Integer(run));
                        crate::style::fit_notifications(window, cx);
                        window.push_notification(note.with_type(kind), cx);
                    });
                }
                Effect::Confirm(ask) => {
                    self.overlays.1 += 1;
                    self.asked = true;
                    let pane = pane.clone();
                    window.defer(cx, move |window, cx| open(ask, pane, window, cx));
                }
                _ => {}
            }
        }
    }
}

/// Give the reader's answer to the runtime and draw what follows from it.
fn answer(pane: &WeakEntity<ViewPane>, agree: bool, cx: &mut App) {
    let _ = pane.update(cx, |pane, cx| {
        pane.asked = false;
        let effects = pane.rt.answer(agree);
        pane.took(effects, cx);
        cx.notify();
    });
}

fn open(ask: Ask, pane: WeakEntity<ViewPane>, window: &mut Window, cx: &mut App) {
    // One answer per dialog: the buttons give it, and closing any other way declines.
    let done = Rc::new(Cell::new(false));
    window.open_alert_dialog(cx, move |alert, _, _| {
        let (title, text) = if ask.title.is_empty() {
            (ask.text.clone(), String::new())
        } else {
            (ask.title.clone(), ask.text.clone())
        };
        let mut alert = alert
            .confirm()
            .title(title)
            .ok_text(ask.ok.clone())
            .cancel_text(ask.cancel.clone());
        if !text.is_empty() {
            alert = alert.description(text);
        }
        alert = match ask.tone {
            Tone::Danger => alert.ok_variant(ButtonVariant::Danger),
            Tone::Warning => alert.ok_variant(ButtonVariant::Warning),
            Tone::Success => alert.ok_variant(ButtonVariant::Success),
            // Deliberate fallback for a variant a later release may add.
            _ => alert,
        };
        let reply = |agree: bool| {
            let (done, pane) = (done.clone(), pane.clone());
            move |cx: &mut App| {
                if !done.replace(true) {
                    answer(&pane, agree, cx);
                }
            }
        };
        let (ok, cancel, close) = (reply(true), reply(false), reply(false));
        alert
            .on_ok(move |_, _, cx| {
                ok(cx);
                true
            })
            .on_cancel(move |_, _, cx| {
                cancel(cx);
                true
            })
            .on_close(move |_, _, cx| close(cx))
    });
}
