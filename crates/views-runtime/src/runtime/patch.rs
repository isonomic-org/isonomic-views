// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Taking a change as patches: only the nodes they name are copied and looked at.

use std::collections::{BTreeMap, BTreeSet};

use views_ir::{Diagnostic, Doc, NodeId, Patch};

use super::Runtime;

impl Runtime {
    /// Bring the document up to `next`, the map that `patches` lead to from the current one
    /// (what an [`views_ir::Artifact`] change returns next to its new `doc()`). The result is
    /// the one [`Runtime::set_doc`] gives for `next`, but only the nodes the patches name are
    /// copied, and only their diagnostics, cached values and data names looked at, so a
    /// streamed chunk costs in proportion to its patches, not to the size of the view.
    ///
    /// The work is that of the patches, plus copying the child lists of the parents they
    /// touch and the map's list of diagnostics.
    ///
    /// Patches that do not lead to `next` are caught when the two maps then differ in size;
    /// the whole of `next` is then taken, as `set_doc` does, and [`Runtime::fallbacks`]
    /// counts it. Builds with debug assertions also check that the maps are equal.
    pub fn apply(&mut self, next: &Doc, patches: &[Patch]) {
        let Some(touched) = self.touched(patches) else {
            // A kind of patch this runtime does not know: take the whole map.
            self.fallbacks.set(self.fallbacks.get() + 1);
            self.set_doc(next.clone());
            return;
        };
        let mut removed = BTreeSet::new();
        let mut spans = Vec::new();
        for id in &touched {
            match next.nodes.get(id) {
                Some(n) => {
                    if let Some(old) = self.doc.nodes.insert(*id, n.clone())
                        && old.span != n.span
                    {
                        spans.push((*id, old.span, n.span));
                    }
                }
                None => {
                    if self.doc.nodes.remove(id).is_some() {
                        removed.insert(*id);
                    }
                }
            }
        }
        self.count(touched.len());
        self.doc.root = next.root;
        self.doc.next_id = next.next_id;
        self.doc.diagnostics.clone_from(&next.diagnostics);
        if self.doc.nodes.len() != next.nodes.len() {
            self.fallbacks.set(self.fallbacks.get() + 1);
            self.set_doc(next.clone());
            return;
        }
        // Wrong patches that keep the number of nodes are caught in test builds.
        debug_assert!(
            self.doc == *next,
            "the patches do not lead to the map given"
        );
        {
            let mut errors = self.errors.borrow_mut();
            for id in removed.iter().filter(|id| **id != 0) {
                let keys: Vec<(NodeId, String)> = (errors.range((*id, String::new())..))
                    .take_while(|((n, _), _)| n == id)
                    .map(|(k, _)| k.clone())
                    .collect();
                self.count(keys.len());
                for k in keys {
                    errors.remove(&k);
                }
            }
        }
        let kept: BTreeSet<NodeId> = touched.difference(&removed).copied().collect();
        follow_spans(&mut self.errors.borrow_mut(), &spans);
        // A formula an edit took away, or a cut left unwritten, takes its error along.
        self.drop_gone_formulas(&kept);
        self.recheck_action_syntax(Some(&kept));
        self.end_orphaned();
        {
            let mut dup = self.dup_keys.borrow_mut();
            for id in &removed {
                dup.remove(id);
            }
        }
        self.forget(&removed);
        self.merge_starts();
        self.fetch_data(Some(&kept));
        self.sync();
    }

    /// Every node whose entry in the map may differ after `patches`: the nodes they name,
    /// the parents whose child lists change, and everything under a removed node. Read
    /// against the map as it stands before them. None for a kind of patch not known here.
    fn touched(&self, patches: &[Patch]) -> Option<BTreeSet<NodeId>> {
        let mut out = BTreeSet::new();
        let parent = |id: &NodeId| self.doc.nodes.get(id).and_then(|n| n.parent);
        for p in patches {
            match p {
                Patch::Insert { parent, node, .. } => {
                    out.insert(node.id);
                    out.extend(*parent);
                }
                Patch::Remove { id } => {
                    out.extend(parent(id));
                    let (mut stack, mut seen) = (vec![*id], BTreeSet::new());
                    while let Some(c) = stack.pop() {
                        if seen.insert(c)
                            && let Some(n) = self.doc.nodes.get(&c)
                        {
                            stack.extend(n.children.iter().copied());
                        }
                    }
                    self.count(seen.len());
                    out.extend(seen);
                }
                Patch::Move { id, parent: to, .. } => {
                    out.extend(parent(id));
                    out.insert(*id);
                    out.insert(*to);
                }
                Patch::SetProp { id, .. }
                | Patch::SetText { id, .. }
                | Patch::SetMeta { id, .. } => {
                    out.insert(*id);
                }
                // Deliberate fallback for a variant a later release may add.
                _ => return None,
            }
        }
        Some(out)
    }

    /// Drop the parsed formulas and cached values of `ids`.
    pub(super) fn forget(&self, ids: &BTreeSet<NodeId>) {
        let (mut parsed, mut cache) = (self.parsed.borrow_mut(), self.cache.borrow_mut());
        for id in ids {
            let n = parsed.drop_node(*id) + cache.drop_node(*id);
            self.count(1 + n);
        }
    }

    /// Count work done by a document update.
    pub(super) fn count(&self, n: usize) {
        self.work.set(self.work.get() + n as u64);
    }

    /// How many nodes and table entries the document updates ([`Runtime::set_doc`],
    /// [`Runtime::apply`]) looked at so far. For tests: an update that touches a few nodes of
    /// a large view stays small here.
    #[doc(hidden)]
    pub fn doc_work(&self) -> u64 {
        self.work.get()
    }

    /// How many times [`Runtime::apply`] was handed patches that did not fit and took the
    /// whole map instead. For tests: zero while the patches come from the artifact.
    #[doc(hidden)]
    pub fn fallbacks(&self) -> u64 {
        self.fallbacks.get()
    }
}

impl Runtime {
    /// After the whole map changed from `old`: errors over a node's span follow the node,
    /// and the errors of formulas the nodes no longer have go.
    pub(super) fn errors_follow(&self, old: &Doc) {
        let with_errors: BTreeSet<NodeId> = self.errors.borrow().keys().map(|k| k.0).collect();
        let spans: Vec<_> = (with_errors.iter())
            .filter_map(|id| Some((*id, old.nodes.get(id)?.span, self.doc.nodes.get(id)?.span)))
            .filter(|(_, was, now)| was != now)
            .collect();
        follow_spans(&mut self.errors.borrow_mut(), &spans);
        self.drop_gone_formulas(&with_errors);
    }

    /// Drop the errors of formulas that the nodes `ids` no longer have, and forget what
    /// those nodes' formulas parsed to and gave, so a formula written back the same way is
    /// read, and reported, again.
    pub(super) fn drop_gone_formulas(&self, ids: &BTreeSet<NodeId>) {
        let mut stale = BTreeSet::new();
        {
            let mut errors = self.errors.borrow_mut();
            for id in ids.iter().filter(|id| **id != 0) {
                let gone: Vec<(NodeId, String)> = (errors.range((*id, String::new())..))
                    .take_while(|((n, _), _)| n == id)
                    .filter(|((n, prop), d)| self.formula_gone(*n, prop, d))
                    .map(|(k, _)| k.clone())
                    .collect();
                self.count(gone.len());
                if !gone.is_empty() {
                    stale.insert(*id);
                }
                for k in gone {
                    errors.remove(&k);
                }
            }
        }
        self.forget(&stale);
    }

    /// True when `d` is the error of a formula that node `id` no longer has under `prop`:
    /// an edit took the prop away or made it literal text, or a cut left it unwritten.
    pub(crate) fn formula_gone(&self, id: NodeId, prop: &str, d: &Diagnostic) -> bool {
        matches!(d.code.as_str(), "expr-syntax" | "expr-eval")
            && self
                .doc
                .nodes
                .get(&id)
                .is_none_or(|n| !n.bindings.contains_key(prop))
    }
}

/// An error drawn over a node's whole span follows the node when its span changes: a node
/// still streaming in grows, and an edit before it moves it. `spans`: node, old, new.
pub(super) fn follow_spans(
    errors: &mut BTreeMap<(NodeId, String), Diagnostic>,
    spans: &[(NodeId, views_ir::Span, views_ir::Span)],
) {
    for (id, was, now) in spans {
        let at = errors.range_mut((*id, String::new())..);
        for (_, d) in at.take_while(|((n, _), _)| n == id) {
            if d.span == Some(*was) {
                d.span = Some(*now);
            }
        }
    }
}
