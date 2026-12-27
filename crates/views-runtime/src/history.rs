// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Undo and redo of what the reader's presses wrote to `local` and `saved`.
//!
//! Each act of the reader (one event, or the answer to a question) is one step, however many
//! paths it wrote. A step remembers both scopes as they were before it, so undoing it puts
//! them back whole. `shared` is never undone: it is every viewer's, and another viewer may
//! have built on it. A request to the host cannot be taken back, so a step that made one
//! is a boundary: nothing before it can be undone, and it cannot be undone itself.

use views_expr::Value;

use crate::{Effect, Runtime, store::add_missing};

/// The most steps kept; the oldest goes first.
pub const MAX_UNDO: usize = 100;

#[derive(Clone, Debug, PartialEq)]
struct Scopes {
    local: Value,
    saved: Value,
}

#[derive(Default)]
pub(crate) struct History {
    undo: Vec<Scopes>,
    redo: Vec<Scopes>,
    /// An undo or redo is running: what it writes is not a new step.
    replaying: bool,
    /// An undo or redo ran in the step now running, which is then no step of its own.
    replayed: bool,
}

impl Runtime {
    fn scopes(&self) -> Scopes {
        Scopes {
            local: self.local.borrow().clone(),
            saved: self.saved_value(),
        }
    }

    /// Run `act` as one step of the reader: what it changes in `local` and `saved` can be
    /// undone, unless it asked the host for something.
    pub(crate) fn step(&self, act: impl FnOnce() -> Vec<Effect>) -> Vec<Effect> {
        if self.more.history.borrow().replaying {
            return act();
        }
        let before = self.scopes();
        self.more.history.borrow_mut().replayed = false;
        let out = act();
        let asked_host = out.iter().any(|e| match e {
            Effect::Waiting { .. } => true,
            Effect::Host { request, ok, .. } => {
                *ok && (request.starts_with("query") || request.starts_with("call"))
            }
            _ => false,
        });
        let mut h = self.more.history.borrow_mut();
        if std::mem::take(&mut h.replayed) {
            return out;
        }
        if asked_host {
            h.undo.clear();
            h.redo.clear();
        } else if before != self.scopes() {
            if h.undo.len() == MAX_UNDO {
                h.undo.remove(0);
            }
            h.undo.push(before);
            h.redo.clear();
        }
        out
    }

    /// Whether [`Runtime::undo`] and [`Runtime::redo`] have a step to take.
    pub fn can_undo(&self) -> (bool, bool) {
        let h = self.more.history.borrow();
        (!h.undo.is_empty(), !h.redo.is_empty())
    }

    /// Put `local` and `saved` back as they were before the reader's last step. One effect
    /// per scope that changed; nothing when there is no step to undo.
    pub fn undo(&self) -> Vec<Effect> {
        self.replay(true)
    }

    /// Take again the last step [`Runtime::undo`] took back.
    pub fn redo(&self) -> Vec<Effect> {
        self.replay(false)
    }

    fn replay(&self, back: bool) -> Vec<Effect> {
        let now = self.scopes();
        let to = {
            let mut h = self.more.history.borrow_mut();
            let Some(to) = (if back { h.undo.pop() } else { h.redo.pop() }) else {
                return vec![];
            };
            if back {
                h.redo.push(now.clone());
            } else {
                h.undo.push(now.clone());
            }
            to
        };
        {
            let mut h = self.more.history.borrow_mut();
            h.replaying = true;
            h.replayed = true;
        }
        let mut out = vec![];
        // Fields an edit of the view added since keep their starting values.
        let local = add_missing(&to.local, &self.local_init.borrow()).unwrap_or(to.local);
        if local != now.local {
            *self.local.borrow_mut() = local.clone();
            self.invalidate("local");
            out.push(Effect::Set {
                path: "local".into(),
                value: local,
            });
        }
        let init = self.more.saved.borrow().init.clone();
        let saved = add_missing(&to.saved, &init).unwrap_or(to.saved);
        if saved != now.saved && self.store_saved(saved.clone()).is_ok() {
            self.invalidate("saved");
            out.push(Effect::Set {
                path: "saved".into(),
                value: saved,
            });
        }
        self.more.history.borrow_mut().replaying = false;
        out
    }
}
