// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What an app that embeds a view does from outside it: hear what the view's actions did,
//! tell it that data or shared state changed, and read or write its state.
//!
//! See `docs/integration.md` for the whole surface and a worked example.

use ui::{Context, EventEmitter, Window};
use views_runtime::{Effect, Value};

use crate::ViewPane;

/// What a [`ViewPane`] tells the app that embeds it. Subscribe with `cx.subscribe(&pane, ..)`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ViewEvent {
    /// Actions ran (a press, a change, a submit, `onLoad`, a timer, a settled request or an
    /// answered question). What they did, in order: state set, host requests and how they
    /// went, requests taken for later, notifications, questions and errors.
    Acted(Vec<Effect>),
    /// Escape was pressed in the view and nothing in it took the key (no tooltip, popup or
    /// dialog to close). An app that holds the view as a block of its own, in a grid or a
    /// document, moves the focus back out to that block.
    Escaped,
}

impl EventEmitter<ViewEvent> for ViewPane {}

impl ViewPane {
    /// The host's data changed: ask it again for `data.<name>` (every source when `None`)
    /// and draw again. `local` and `shared` state and component state are kept.
    pub fn reload_data(&mut self, name: Option<&str>, cx: &mut Context<Self>) {
        self.rt.reload_data(name);
        cx.notify();
    }

    /// Read state by a dotted path: `local.open`, `shared.seats`, `data.sales.total`,
    /// `request.orders.pending`. Anything else is null.
    pub fn state(&self, path: &str) -> Value {
        self.rt.state(path)
    }

    /// Write `local.*` or `shared.*` state by a dotted path and draw again. Anything else is
    /// an error and changes nothing.
    pub fn set_state(
        &mut self,
        path: &str,
        value: Value,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        self.rt.set_state(path, value)?;
        cx.notify();
        Ok(())
    }

    /// Another viewer (or the app) changed the shared store this pane reads: draw again with
    /// its new values. A pane also picks them up on its next frame by itself.
    pub fn shared_changed(&mut self, cx: &mut Context<Self>) {
        self.rt.sync();
        cx.notify();
    }

    /// Requests the host took for later and has not settled: ticket, and `query name` or
    /// `call name`. Answer each with [`ViewPane::settle`].
    pub fn waiting(&self) -> Vec<(u64, String)> {
        self.rt.waiting()
    }

    /// Seconds of host time after which a waiting request fails with "timed out"; `None`
    /// (the default) waits for as long as the host takes. See
    /// [`Runtime::set_request_timeout`](views_runtime::Runtime::set_request_timeout).
    pub fn set_request_timeout(&mut self, seconds: Option<f64>) {
        self.rt.set_request_timeout(seconds);
    }

    /// Move the keyboard's focus into the view: to its first control, or its last when
    /// `last`, as an app does when Tab (or Shift-Tab) reaches the block that holds the view.
    /// Tab and Shift-Tab then move through the view's controls and on to the app's, in one
    /// order. False when the view has nothing to focus.
    pub fn focus_into(&mut self, last: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let pane = self.focus.get_or_insert_with(|| cx.focus_handle()).clone();
        window.focus(&pane, cx);
        if last {
            window.focus_prev(cx);
        } else {
            window.focus_next(cx);
        }
        let landed = pane.contains_focused(window, cx) && !pane.is_focused(window);
        if !landed {
            window.blur(cx);
        }
        landed
    }
}
