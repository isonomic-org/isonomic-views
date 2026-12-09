// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Matching the children of a kept node to the old ones, so IDs follow content.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::{Tmp, fp_of};
use crate::{Doc, Node, NodeId};

/// Match new children to old ones, in three steps. Explicit keys match first. Then finished
/// subtrees whose content did not change find their old node wherever it moved: as many as
/// possible in order, the rest (moved out of order) to the first free identical old node, so
/// identical twins keep their order. The rest are aligned in order, preferring nodes an open
/// one can grow into (score 2) over same-tag nodes (score 1). Only a node whose source has
/// fully arrived counts as identical, and ties go to the earliest match, so a source that only
/// grew keeps every node where it was. Keyed matches are fixed points for the old open
/// element: of matchings that score the same, one that does not pair it across a keyed match
/// wins.
pub(super) fn align(prev: Option<&Doc>, old: &[&Node], new: &[Tmp]) -> Vec<Option<NodeId>> {
    let mut out = vec![None; new.len()];
    let Some(prev) = prev else { return out };
    if old.is_empty() {
        return out;
    }
    let key_of = |o: &Node| o.prop("key").or(o.binding("key")).map(str::to_string);
    let old_keys: Vec<Option<String>> = old.iter().map(|o| key_of(o)).collect();
    let mut used = vec![false; old.len()];
    for (j, n) in new.iter().enumerate() {
        if let Some(k) = &n.key
            && let Some(i) = (0..old.len())
                .position(|i| !used[i] && old[i].tag == n.tag && old_keys[i].as_ref() == Some(k))
        {
            used[i] = true;
            out[j] = Some(old[i].id);
        }
    }
    let oi: Vec<usize> = (0..old.len()).filter(|&i| !used[i]).collect();
    let nj: Vec<usize> = (0..new.len()).filter(|&j| out[j].is_none()).collect();
    if oi.is_empty() || nj.is_empty() {
        return out;
    }
    let mut memo = HashMap::new();
    let ofp: Vec<u64> = oi
        .iter()
        .map(|&i| fp_of(prev, old[i].id, &mut memo))
        .collect();
    let compatible = |a: usize, b: usize| -> bool {
        let (o, n) = (old[oi[a]], &new[nj[b]]);
        let keys_clash = matches!((&old_keys[oi[a]], &n.key), (Some(x), Some(y)) if x != y);
        o.kind == n.kind && o.tag == n.tag && !keys_clash
    };
    // Only finished nodes are identical: a node still open may yet differ, so it is matched
    // by what it grew from (score 2), not by a finished sibling with the same content.
    let identical =
        |a: usize, b: usize| old[oi[a]].complete && new[nj[b]].complete && ofp[a] == new[nj[b]].fp;
    // A node still open can grow into any new node that has all it had. Preferring such a
    // node (score 2) keeps an open node's ID when a sibling of the same tag is added or
    // removed before it; while the source only grows, ties still keep the earliest pairs.
    let grows: Vec<Vec<bool>> = (0..oi.len())
        .map(|a| {
            let o = old[oi[a]];
            if o.complete {
                return vec![];
            }
            (0..nj.len())
                .map(|b| compatible(a, b) && grows_into(prev, o, &new[nj[b]], &mut memo))
                .collect()
        })
        .collect();
    // Identical subtrees first, wherever they moved, so a node matched by place never takes
    // the ID of a sibling that only moved. First as many as possible in order: of those
    // sets, the one that leaves the most of the rest in order too (a sibling edited into a
    // copy of another keeps its place). Then the rest, out of order.
    let keyed_new: Vec<bool> = out.iter().map(Option::is_some).collect();
    let mut old_taken = vec![false; oi.len()];
    let mut new_taken = vec![false; nj.len()];
    let same = |a: usize, b: usize| compatible(a, b) && identical(a, b);
    let finished: HashSet<u64> = (0..oi.len())
        .filter(|&a| old[oi[a]].complete)
        .map(|a| ofp[a])
        .collect();
    if nj
        .iter()
        .any(|&j| new[j].complete && finished.contains(&new[j].fp))
    {
        let whole = 2 * (oi.len().min(nj.len()) as i64 + 1) + 1;
        let order = |a: usize, b: usize| -> i64 {
            if same(a, b) {
                whole
            } else if !compatible(a, b) {
                0
            } else if grows.get(a).and_then(|g| g.get(b)) == Some(&true) {
                2
            } else {
                1
            }
        };
        for (a, b) in lcs(oi.len(), nj.len(), order) {
            if same(a, b) {
                old_taken[a] = true;
                new_taken[b] = true;
                out[nj[b]] = Some(old[oi[a]].id);
            }
        }
        for b in 0..nj.len() {
            if !new_taken[b]
                && let Some(a) = (0..oi.len()).find(|&a| !old_taken[a] && same(a, b))
            {
                old_taken[a] = true;
                new_taken[b] = true;
                out[nj[b]] = Some(old[oi[a]].id);
            }
        }
    }
    // Keyed siblings matched above are fixed points: a pair whose two nodes have a different
    // number of keyed matches before them crosses one. Such a pair of the old open element
    // costs one unit, and every score is scaled past the number of pairs, so this only chooses
    // between matchings that are otherwise equal: an open node next to a keyed sibling keeps
    // its place, not the ID of a sibling added on the keyed node's other side. Finished nodes
    // are charged nothing, and without a keyed match nothing changes.
    let before = |matched: &[bool]| -> Vec<usize> {
        let mut n = 0;
        matched
            .iter()
            .map(|&m| {
                let here = n;
                n += usize::from(m);
                here
            })
            .collect()
    };
    let old_before = before(&used);
    let new_before = before(&keyed_new);
    let old_seg: Vec<usize> = oi.iter().map(|&i| old_before[i]).collect();
    let new_seg: Vec<usize> = nj.iter().map(|&j| new_before[j]).collect();
    let any_keyed = used.iter().any(|&u| u);
    let scale = (oi.len().min(nj.len()) + 1) as i64;
    let base = |a: usize, b: usize| -> i64 {
        if !compatible(a, b) {
            -1
        } else if grows.get(a).and_then(|g| g.get(b)) == Some(&true) {
            2
        } else {
            1
        }
    };
    let open = |a: usize| !old[oi[a]].complete;
    // A finished new node whose content the finished old nodes hold at least as often as the
    // finished new ones do can get its ID from one of them,
    // so the open element is charged for taking it. When the source only grew, the open
    // element's finished copy is one more than the old ones hold, and nothing is charged.
    let mut twin = vec![false; nj.len()];
    if any_keyed && (0..oi.len()).any(open) {
        let mut held: HashMap<u64, isize> = HashMap::new();
        for a in (0..oi.len()).filter(|&a| old[oi[a]].complete) {
            *held.entry(ofp[a]).or_default() += 1;
        }
        for &j in &nj {
            if new[j].complete {
                *held.entry(new[j].fp).or_default() -= 1;
            }
        }
        for (b, t) in twin.iter_mut().enumerate() {
            let n = &new[nj[b]];
            *t = n.complete && held.get(&n.fp).is_some_and(|&d| d >= 0);
        }
    }
    let score = |a: usize, b: usize| -> i64 {
        let s = base(a, b);
        if s < 0 {
            return s;
        }
        let charged = any_keyed && open(a) && (old_seg[a] != new_seg[b] || twin[b]);
        s * scale - i64::from(charged)
    };
    // Over the nodes still free only, so ties keep the earliest of those.
    let ra: Vec<usize> = (0..oi.len()).filter(|&a| !old_taken[a]).collect();
    let rb: Vec<usize> = (0..nj.len()).filter(|&b| !new_taken[b]).collect();
    for (a, b) in lcs(ra.len(), rb.len(), |a, b| score(ra[a], rb[b])) {
        out[nj[rb[b]]] = Some(old[oi[ra[a]]].id);
    }
    out
}

/// The open node `o` could have become `n` by more source arriving: same kind and tag, every
/// prop and binding it had with the same value, its finished children unchanged and its open
/// ones grown, and text that continues its text. An element without children may still be in
/// its opening tag, where a later attribute of the same name can change a value, so its props
/// and bindings are not compared.
fn grows_into(prev: &Doc, o: &Node, n: &Tmp, memo: &mut HashMap<NodeId, u64>) -> bool {
    if o.kind != n.kind || o.tag != n.tag || o.children.len() > n.children.len() {
        return false;
    }
    let kept = |a: &BTreeMap<String, String>, b: &BTreeMap<String, String>| {
        a.iter().all(|(k, v)| b.get(k) == Some(v))
    };
    let head_done = !o.children.is_empty();
    if head_done && (!kept(&o.props, &n.props) || !kept(&o.bindings, &n.bindings)) {
        return false;
    }
    // An entity cut by the end of the input is decoded once it is complete, so compare only
    // the text before the last '&'.
    let settled = o.text.rfind('&').map_or(o.text.as_str(), |i| &o.text[..i]);
    if !n.text.starts_with(settled) {
        return false;
    }
    o.children.iter().zip(&n.children).all(|(c, nc)| {
        let Some(c) = prev.nodes.get(c) else {
            return false;
        };
        if c.complete {
            fp_of(prev, c.id, memo) == nc.fp
        } else {
            grows_into(prev, c, nc, memo)
        }
    })
}

/// Weighted longest common subsequence of `h` old and `w` new nodes under `score` (a pair
/// with a score of 0 or less never matches), over suffixes and read forward, so ties keep
/// the earliest pairs.
fn lcs(h: usize, w: usize, score: impl Fn(usize, usize) -> i64) -> Vec<(usize, usize)> {
    let at = |a: usize, b: usize| a * (w + 1) + b;
    let mut dp = vec![0i64; (h + 1) * (w + 1)];
    for a in (0..h).rev() {
        for b in (0..w).rev() {
            let mut best = dp[at(a + 1, b)].max(dp[at(a, b + 1)]);
            let s = score(a, b);
            if s > 0 {
                best = best.max(dp[at(a + 1, b + 1)] + s);
            }
            dp[at(a, b)] = best;
        }
    }
    let (mut a, mut b) = (0, 0);
    let mut pairs = Vec::new();
    while a < h && b < w {
        let s = score(a, b);
        let here = dp[at(a, b)];
        if s > 0 && here == dp[at(a + 1, b + 1)] + s {
            pairs.push((a, b));
            a += 1;
            b += 1;
        } else if here == dp[at(a, b + 1)] {
            b += 1;
        } else {
            a += 1;
        }
    }
    pairs
}
