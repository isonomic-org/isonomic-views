// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Frames for changes other viewers make to `shared` state. The pane listens to its store
//! and asks for a frame when a change it did not make itself arrives, so nothing polls.

use std::{cell::Cell, rc::Rc};

use ui::Context;
use views_runtime::{Change, Listener};

use crate::ViewPane;

impl ViewPane {
    /// Listen to the store, once, from the first frame on. A store that never tells (one that
    /// keeps the default `subscribe`) is still read at the start of every frame.
    pub(crate) fn watch_shared(&mut self, cx: &mut Context<Self>) {
        if self.watching.is_some() {
            return;
        }
        // One frame for a burst of changes: the listener asks again only once the last ask
        // has run.
        let asked = Rc::new(Cell::new(false));
        let exec = cx.foreground_executor().clone();
        let app = cx.to_async();
        let pane = cx.weak_entity();
        let listener: Listener = Rc::new(move |_: &Change| {
            if asked.replace(true) {
                return;
            }
            let (asked, mut app, pane) = (asked.clone(), app.clone(), pane.clone());
            exec.spawn(async move {
                asked.set(false);
                // The pane's own writes were seen as they were made: only a change from
                // elsewhere moves the version past what the runtime saw.
                let _ = pane.update(&mut app, |p, cx| {
                    if p.rt.sync() {
                        cx.notify();
                    }
                });
            })
            .detach();
        });
        self.watching = Some(self.rt.watch_shared(listener));
    }
}

impl Drop for ViewPane {
    fn drop(&mut self) {
        if let Some(Some(id)) = self.watching.take() {
            self.rt.unwatch_shared(id);
        }
    }
}
