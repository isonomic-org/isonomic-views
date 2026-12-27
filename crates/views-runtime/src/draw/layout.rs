// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where a diagram's nodes go. A flow is laid out in layers: cycles are broken by turning
//! back the edges that close them, each node sits one layer below the furthest node that
//! leads to it, and the order inside each layer is swept a few times to cut crossings. A
//! tree centres each parent over its children. The same input always gives the same layout.

/// More nodes or edges than these are left out of a diagram, with a problem.
pub const MAX_NODES: usize = 500;
pub const MAX_EDGES: usize = 2_000;
/// How many times the layer order is swept down and up.
const SWEEPS: usize = 4;

/// Where each node sits, by its place in the input.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    /// Slot across (0 is the first) and layer down, per node.
    pub at: Vec<(f64, usize)>,
    /// Per edge: drawn against its direction, because it closes a cycle.
    pub back: Vec<bool>,
    /// How many layers and how many slots across the widest one takes.
    pub layers: usize,
    pub across: f64,
}

/// Lays out `n` nodes joined by `edges` (from, to); edges naming a node that is not there,
/// or a node itself, are ignored.
pub fn layout_flow(n: usize, edges: &[(usize, usize)]) -> Layout {
    let ok = |&(a, b): &(usize, usize)| a < n && b < n && a != b;
    let back = back_edges(n, edges);
    // The edges as drawn: from the upper layer to the lower.
    let down: Vec<(usize, usize)> = (edges.iter().zip(&back))
        .filter(|(e, _)| ok(e))
        .map(|(&(a, b), &r)| if r { (b, a) } else { (a, b) })
        .collect();
    let layer = layers(n, &down);
    let count = layer.iter().copied().max().map_or(0, |m| m + 1);
    let mut rows: Vec<Vec<usize>> = vec![vec![]; count];
    for v in 0..n {
        rows[layer[v]].push(v);
    }
    let mut place = vec![0.0; n];
    let set = |rows: &Vec<Vec<usize>>, place: &mut Vec<f64>| {
        for r in rows {
            for (i, &v) in r.iter().enumerate() {
                place[v] = i as f64;
            }
        }
    };
    set(&rows, &mut place);
    for _ in 0..SWEEPS {
        for r in 1..count {
            order_by(&mut rows[r], &down, &place, true);
            set(&rows, &mut place);
        }
        for r in (0..count.saturating_sub(1)).rev() {
            order_by(&mut rows[r], &down, &place, false);
            set(&rows, &mut place);
        }
    }
    let widest = rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut at = vec![(0.0, 0); n];
    for r in &rows {
        // Each layer is centred under the widest.
        let lead = (widest - r.len()) as f64 / 2.0;
        for (i, &v) in r.iter().enumerate() {
            at[v] = (lead + i as f64, layer[v]);
        }
    }
    Layout {
        at,
        back,
        layers: count,
        across: widest as f64,
    }
}

/// Lays out a tree (or several): each parent centred over its children, leaves side by
/// side. `None` when some node has two parents or the edges make a cycle.
pub fn layout_tree(n: usize, edges: &[(usize, usize)]) -> Option<Layout> {
    let mut parent: Vec<Option<usize>> = vec![None; n];
    let mut kids: Vec<Vec<usize>> = vec![vec![]; n];
    for &(a, b) in edges {
        if a >= n || b >= n || a == b {
            continue;
        }
        if parent[b].is_some_and(|p| p != a) {
            return None;
        }
        if parent[b].is_none() {
            parent[b] = Some(a);
            kids[a].push(b);
        }
    }
    let mut at = vec![(0.0, 0); n];
    let mut seen = vec![false; n];
    let mut next = 0.0;
    let mut deepest = 0;
    for root in (0..n).filter(|&v| parent[v].is_none()) {
        place_tree(root, 0, &kids, &mut at, &mut seen, &mut next, &mut deepest);
    }
    // A node never reached hangs in a cycle.
    if seen.iter().any(|s| !s) {
        return None;
    }
    Some(Layout {
        at,
        back: vec![false; edges.len()],
        layers: if n == 0 { 0 } else { deepest + 1 },
        across: next,
    })
}

fn place_tree(
    v: usize,
    depth: usize,
    kids: &[Vec<usize>],
    at: &mut [(f64, usize)],
    seen: &mut [bool],
    next: &mut f64,
    deepest: &mut usize,
) {
    seen[v] = true;
    *deepest = (*deepest).max(depth);
    let mut first = None;
    let mut last = 0.0;
    for &k in &kids[v] {
        if seen[k] {
            continue;
        }
        place_tree(k, depth + 1, kids, at, seen, next, deepest);
        first.get_or_insert(at[k].0);
        last = at[k].0;
    }
    let x = match first {
        Some(f) => (f + last) / 2.0,
        None => {
            *next += 1.0;
            *next - 1.0
        }
    };
    at[v] = (x, depth);
}

/// Which edges close a cycle, found by a depth-first walk in input order.
fn back_edges(n: usize, edges: &[(usize, usize)]) -> Vec<bool> {
    let mut out: Vec<Vec<(usize, usize)>> = vec![vec![]; n];
    for (i, &(a, b)) in edges.iter().enumerate() {
        if a < n && b < n && a != b {
            out[a].push((b, i));
        }
    }
    // 0 unseen, 1 on the walk, 2 done.
    let mut state = vec![0u8; n];
    let mut back = vec![false; edges.len()];
    for s in 0..n {
        if state[s] != 0 {
            continue;
        }
        let mut stack = vec![(s, 0usize)];
        state[s] = 1;
        while let Some(&mut (v, ref mut k)) = stack.last_mut() {
            if let Some(&(w, e)) = out[v].get(*k) {
                *k += 1;
                match state[w] {
                    0 => {
                        state[w] = 1;
                        stack.push((w, 0));
                    }
                    1 => back[e] = true,
                    _ => {}
                }
            } else {
                state[v] = 2;
                stack.pop();
            }
        }
    }
    back
}

/// Each node's layer: one below the furthest node with an edge to it.
fn layers(n: usize, down: &[(usize, usize)]) -> Vec<usize> {
    let mut ins = vec![0usize; n];
    let mut out: Vec<Vec<usize>> = vec![vec![]; n];
    for &(a, b) in down {
        ins[b] += 1;
        out[a].push(b);
    }
    let mut layer = vec![0usize; n];
    let mut ready: std::collections::VecDeque<usize> = (0..n).filter(|&v| ins[v] == 0).collect();
    while let Some(v) = ready.pop_front() {
        for &w in &out[v] {
            layer[w] = layer[w].max(layer[v] + 1);
            ins[w] -= 1;
            if ins[w] == 0 {
                ready.push_back(w);
            }
        }
    }
    layer
}

/// Orders a layer by the mean place of the nodes each is joined to in the layer above
/// (`from_above`) or below; a node joined to none keeps its place.
fn order_by(row: &mut [usize], down: &[(usize, usize)], place: &[f64], from_above: bool) {
    let mean = |v: usize| {
        let (sum, k) = down
            .iter()
            .filter_map(|&(a, b)| match from_above {
                true if b == v => Some(place[a]),
                false if a == v => Some(place[b]),
                _ => None,
            })
            .fold((0.0, 0usize), |(s, k), p| (s + p, k + 1));
        if k == 0 { place[v] } else { sum / k as f64 }
    };
    let mut keyed: Vec<(f64, f64, usize)> = row.iter().map(|&v| (mean(v), place[v], v)).collect();
    keyed.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    for (slot, k) in row.iter_mut().zip(keyed) {
        *slot = k.2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_follow_the_edges() {
        let l = layout_flow(4, &[(0, 1), (0, 2), (1, 3), (2, 3)]);
        let layer: Vec<usize> = l.at.iter().map(|a| a.1).collect();
        assert_eq!(layer, vec![0, 1, 1, 2]);
        assert_eq!(l.layers, 3);
        assert_eq!(l.across, 2.0);
    }

    #[test]
    fn cycles_are_broken() {
        let l = layout_flow(3, &[(0, 1), (1, 2), (2, 0)]);
        assert_eq!(l.back, vec![false, false, true]);
        assert_eq!(l.at.iter().map(|a| a.1).collect::<Vec<_>>(), vec![0, 1, 2]);
    }

    #[test]
    fn disconnected_parts_and_bad_edges() {
        let l = layout_flow(3, &[(0, 0), (0, 9), (1, 2)]);
        assert_eq!(l.at[0].1, 0);
        assert_eq!(l.at[2].1, 1);
        assert_eq!(layout_flow(0, &[]).layers, 0);
    }

    #[test]
    fn same_input_same_layout() {
        let edges: Vec<(usize, usize)> = (0..300).map(|i| (i % 97, (i * 7 + 3) % 200)).collect();
        assert_eq!(layout_flow(200, &edges), layout_flow(200, &edges));
    }

    #[test]
    fn sweeps_untangle_a_crossing() {
        // 0 leads to 3 and 1 to 2: swapping the lower layer removes the crossing.
        let l = layout_flow(4, &[(0, 3), (1, 2)]);
        assert!(l.at[3].0 < l.at[2].0);
    }

    #[test]
    fn trees_centre_parents() {
        let t = layout_tree(4, &[(0, 1), (0, 2), (2, 3)]).unwrap();
        assert_eq!(t.at[1], (0.0, 1));
        assert_eq!(t.at[3], (1.0, 2));
        assert_eq!(t.at[0], (0.5, 0));
        assert!(layout_tree(3, &[(0, 2), (1, 2)]).is_none());
        assert!(layout_tree(2, &[(0, 1), (1, 0)]).is_none());
    }
}
