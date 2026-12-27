// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a node does when a request its actions started ends: its `onSuccess` actions run
//! once the list that made the request is done, and its `onError` actions run when the
//! request fails, with the message as `event`. Each runs for the last `query` or `call`
//! of the list. A list stopped by a question runs neither, and the requests of a hook
//! run no hook. While a request a node's list started waits for its answer the node is
//! busy ([`Runtime::busy`]).

use views_expr::Value;
use views_ir::NodeId;

use crate::{Effect, Frame, Runtime};

/// How the last request of an action list ended: none yet, a success, or a failure and
/// its message.
pub(crate) type Ended = Option<Result<(), String>>;

/// The action props that run when a request ends.
const HOOKS: [&str; 2] = ["onSuccess", "onError"];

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
        if HOOKS.contains(&prop) {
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
        self.requests
            .borrow()
            .waiting
            .iter()
            .any(|w| w.id == Some(id) && w.frame.inst == frame.inst)
    }
}
