// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a node does when a request its press (`onClick`) or submit (`onSubmit`) started
//! ends: its `onSuccess` actions run once that list is done, and its `onError` actions run
//! when the request fails, with the message as `event`. Each runs for the last `query` or
//! `call` of the list. A list stopped by a question runs neither, and requests from other
//! lists (`onHover`, the hooks themselves) run no hook. While a request its press or submit
//! started waits for its answer the node is busy ([`Runtime::busy`]).

use views_expr::Value;
use views_ir::NodeId;

use crate::{Effect, Frame, Runtime};

/// How the last request of an action list ended: none yet, a success, or a failure and
/// its message.
pub(crate) type Ended = Option<Result<(), String>>;

/// The lists whose requests run the hooks and make a node busy: a press and a submit. A
/// request from `onHover`, a hook or any other list does neither.
const STARTERS: [&str; 2] = ["onClick", "onSubmit"];

/// How the request whose effect is `eff` ended, if it did.
pub(crate) fn ended_by(eff: &Effect) -> Ended {
    match eff {
        Effect::Host { ok: true, .. } => Some(Ok(())),
        Effect::Host {
            ok: false, message, ..
        } => Some(Err(message.clone().unwrap_or_default())),
        Effect::Error(m) => Some(Err(m.clone())),
        _ => None,
    }
}

impl Runtime {
    /// Run the hook of node `id` for how the last request of its list `prop` ended.
    pub(crate) fn request_ended(
        &self,
        id: NodeId,
        prop: &str,
        frame: &Frame,
        ended: Ended,
    ) -> Vec<Effect> {
        if !STARTERS.contains(&prop) {
            return vec![];
        }
        match ended {
            Some(Ok(())) if self.has(id, "onSuccess") => {
                self.dispatch_list(id, "onSuccess", frame, Value::Null)
            }
            Some(Err(m)) if self.has(id, "onError") => {
                self.dispatch_list(id, "onError", frame, Value::str(m))
            }
            _ => vec![],
        }
    }

    /// Whether a request that an action list of node `id`, in this loop instance, started is
    /// waiting for its answer. A busy button shows a spinner and takes no press.
    pub fn busy(&self, id: NodeId, frame: &Frame) -> bool {
        self.requests.borrow().waiting.iter().any(|w| {
            w.id == Some(id) && w.frame.inst == frame.inst && STARTERS.contains(&w.prop.as_str())
        })
    }
}
