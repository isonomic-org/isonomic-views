// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-node tables of parsed formulas and cached values, so the entries of one node can be
//! dropped without looking at the others.

use std::{borrow::Borrow, collections::HashMap, hash::Hash};

use views_ir::NodeId;

/// Entries grouped by the node they belong to, with their total count.
pub(crate) struct ByNode<K, V> {
    map: HashMap<NodeId, HashMap<K, V>>,
    len: usize,
}

impl<K, V> Default for ByNode<K, V> {
    fn default() -> Self {
        ByNode {
            map: HashMap::new(),
            len: 0,
        }
    }
}

impl<K: Eq + Hash, V> ByNode<K, V> {
    pub(crate) fn get<Q>(&self, id: NodeId, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.map.get(&id)?.get(key)
    }

    pub(crate) fn insert(&mut self, id: NodeId, key: K, value: V) {
        if self.map.entry(id).or_default().insert(key, value).is_none() {
            self.len += 1;
        }
    }

    /// Drop every entry of `id`; how many there were.
    pub(crate) fn drop_node(&mut self, id: NodeId) -> usize {
        let n = self.map.remove(&id).map_or(0, |m| m.len());
        self.len -= n;
        n
    }

    /// Keep the entries `keep` says yes to.
    pub(crate) fn retain(&mut self, mut keep: impl FnMut(&V) -> bool) {
        let mut len = 0;
        self.map.retain(|_, m| {
            m.retain(|_, v| keep(v));
            len += m.len();
            !m.is_empty()
        });
        self.len = len;
    }

    pub(crate) fn clear(&mut self) {
        self.map.clear();
        self.len = 0;
    }

    pub(crate) fn len(&self) -> usize {
        self.len
    }

    /// The nodes that have entries.
    pub(crate) fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.map.keys().copied()
    }
}
