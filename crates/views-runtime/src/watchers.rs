// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Watch`: actions that run when a value changes.
//!
//! A `Watch` draws nothing. At the start of each frame, and after each list of actions the
//! reader starts, every shown watcher works out its `value`; one whose value differs from
//! what it saw last runs its `onChange` with the new value as `event`. The first look only
//! notes the value, and so does a look after the formula itself was edited, so a watcher
//! that arrives, streams in or is rewritten runs nothing by itself. A watcher hidden by an
//! `If`, or inside a `For`, is not shown and runs nothing. Nobody pressed anything, so as
//! for `Timer`, `call` and `open` need a `confirm` first.
//!
//! What a watcher writes may change what another watches; they look again, up to
//! [`MAX_WATCH_ROUNDS`] times. Past that the watchers chase each other, and the last one to
//! run is reported with `watch-loop`.

use std::collections::BTreeMap;

use views_expr::Value;
use views_ir::{Diagnostic, Kind, NodeId, Severity};

use crate::{Effect, Frame, Runtime};

/// The most times the watchers look again after one of them ran, in one go.
pub const MAX_WATCH_ROUNDS: usize = 8;

/// The tag of a watcher, and the prop that holds its actions.
pub const WATCH: &str = "Watch";
pub const ON_CHANGE: &str = "onChange";

/// What each watcher saw last: its formula and the value it gave.
pub(crate) type Watched = BTreeMap<NodeId, (String, Value)>;

impl Runtime {
    /// The watchers in the document, complete, shown in this frame's state, in document order.
    fn watchers(&self) -> Vec<NodeId> {
        let mut rows = Default::default();
        let mut found: Vec<(Vec<u64>, NodeId)> = (self.doc.nodes.values())
            .filter(|n| n.kind == Kind::Element && n.tag == WATCH && n.complete)
            .filter_map(|n| {
                let r = self.reach(n.id, &Frame::root(), &mut rows)?;
                r.frame.inst.0.is_empty().then_some((r.order, n.id))
            })
            .collect();
        found.sort();
        found.into_iter().map(|(_, id)| id).collect()
    }

    /// Run the watchers whose value changed (see the module notes). The effects of what they
    /// ran, in order.
    pub fn run_watchers(&self) -> Vec<Effect> {
        let mut out = vec![];
        if !self.doc.nodes.values().any(|n| n.tag == WATCH) {
            self.more.watched.borrow_mut().clear();
            return out;
        }
        self.sync();
        let _by = self.started(true);
        let _act = self.acting(None);
        let mut last = None;
        for _ in 0..=MAX_WATCH_ROUNDS {
            let ids = self.watchers();
            self.more
                .watched
                .borrow_mut()
                .retain(|id, _| ids.contains(id));
            last = None;
            for id in ids {
                let src = (self.doc.nodes[&id].bindings.get("value"))
                    .cloned()
                    .unwrap_or_default();
                let v = self.eval(id, "value", &Frame::root());
                let seen = (self.more.watched.borrow_mut()).insert(id, (src.clone(), v.clone()));
                if seen.is_none_or(|(was_src, was)| was_src != src || was == v) {
                    continue;
                }
                last = Some(id);
                out.extend(self.dispatch_list(id, ON_CHANGE, &Frame::root(), v));
            }
            if last.is_none() {
                break;
            }
        }
        match last {
            Some(id) => {
                let msg = format!(
                    "watchers kept changing each other's values after {MAX_WATCH_ROUNDS} rounds; \
                     the last one was stopped"
                );
                let mut d = Diagnostic::new("watch-loop", Severity::Warning, msg);
                if let Some(n) = self.doc.nodes.get(&id) {
                    d = d.on(n);
                }
                self.errors.borrow_mut().insert((id, ON_CHANGE.into()), d);
            }
            None => self
                .errors
                .borrow_mut()
                .retain(|_, d| d.code != "watch-loop"),
        }
        out
    }
}
