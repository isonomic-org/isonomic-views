// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The order of a diff and the round trip `apply(old, diff(old, new)) == new`. Beyond `ir.rs`
//! and `edit_changes.rs`: keyed
//! reorders, moves between parents and a whole stream replayed onto an empty map.

use std::collections::{BTreeMap, HashMap};

use views_ir::{Artifact, Doc, Kind, Limits, Node, NodeId, Patch, Span, apply, diff};

fn lim() -> Limits {
    Limits::default()
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}

fn same(a: &Doc, b: &Doc) -> bool {
    a.root == b.root && a.nodes == b.nodes
}

fn tagged(d: &Doc, tag: &str) -> NodeId {
    d.preorder()
        .into_iter()
        .find(|id| d.nodes[id].tag == tag)
        .unwrap_or_else(|| panic!("no {tag}"))
}

fn keyed_col(keys: &[usize]) -> String {
    let kids: String = keys
        .iter()
        .map(|k| format!("<Card key=\"k{k}\">c{k}</Card>"))
        .collect();
    format!("<View><Col>{kids}</Col></View>")
}

/// A hand-built element; links are set by `link`.
fn el(id: NodeId, tag: &str) -> Node {
    Node {
        id,
        kind: Kind::Element,
        tag: tag.into(),
        props: BTreeMap::new(),
        bindings: BTreeMap::new(),
        text: String::new(),
        children: vec![],
        parent: None,
        span: Span::default(),
        complete: true,
    }
}

/// A map from `(id, tag, parent)` rows, children in row order.
fn map(rows: &[(NodeId, &str, Option<NodeId>)]) -> Doc {
    let mut d = Doc::default();
    for (id, tag, parent) in rows {
        let mut n = el(*id, tag);
        n.parent = *parent;
        d.nodes.insert(*id, n);
        match parent {
            Some(p) => d.nodes.get_mut(p).unwrap().children.push(*id),
            None => d.root = Some(*id),
        }
    }
    d.next_id = rows.iter().map(|r| r.0).max().unwrap_or(0) + 1;
    d
}

/// Check the documented order: removes first, in old document order; then everything else in
/// new document order.
fn assert_diff_order(a: &Doc, b: &Doc, patches: &[Patch], what: &str) {
    let old_pos: HashMap<NodeId, usize> = a
        .preorder()
        .into_iter()
        .enumerate()
        .map(|(i, id)| (id, i))
        .collect();
    let new_pos: HashMap<NodeId, usize> = b
        .preorder()
        .into_iter()
        .enumerate()
        .map(|(i, id)| (id, i))
        .collect();
    let first_other = patches
        .iter()
        .position(|p| !matches!(p, Patch::Remove { .. }))
        .unwrap_or(patches.len());
    let mut last = 0;
    for p in &patches[..first_other] {
        let Patch::Remove { id } = p else {
            unreachable!()
        };
        assert!(old_pos[id] >= last, "{what}: removes out of order");
        last = old_pos[id];
    }
    let mut last = 0;
    for p in &patches[first_other..] {
        let id = match p {
            Patch::Remove { .. } => panic!("{what}: a remove after other patches"),
            Patch::Insert { node, .. } => node.id,
            Patch::Move { id, .. }
            | Patch::SetProp { id, .. }
            | Patch::SetText { id, .. }
            | Patch::SetMeta { id, .. } => *id,
        };
        assert!(new_pos[&id] >= last, "{what}: {p:?} out of new order");
        last = new_pos[&id];
    }
}

/// Given an edit that removes two cards, inserts one, moves one and changes a prop,
/// when it is diffed, then both removes come first in old order and every later patch follows
/// the new document order.
#[test]
fn removes_lead_then_new_document_order() {
    let a = Doc::parse(
        r#"<View><Card key="a">a</Card><Card key="b">b</Card><Card key="c" tone="x">c</Card><Card key="d">d</Card></View>"#,
        &lim(),
    );
    let (b, patches) = a.reparse(
        r#"<View><Card key="c" tone="y">c</Card><Card key="e">e</Card><Card key="a">a</Card></View>"#,
        &lim(),
    );
    assert!(matches!(patches[0], Patch::Remove { .. }));
    assert!(matches!(patches[1], Patch::Remove { .. }));
    assert!(!matches!(patches[2], Patch::Remove { .. }));
    assert_diff_order(&a, &b, &patches, "fixed");
}

/// Given random edits of nested keyed and unkeyed children, when each is diffed,
/// then the order rule holds for every patch list.
#[test]
fn the_order_rule_holds_for_random_edits() {
    let pieces = [
        "<Text>x</Text>",
        "<Card key=\"p\">p</Card>",
        "<Card key=\"q\" tone=\"t\">q</Card>",
        "<Row><Text>r</Text><Badge>b</Badge></Row>",
        "{shared.a}",
        "plain",
    ];
    let mut rng = Rng(11);
    let mut items: Vec<&str> = vec![];
    let mut doc = Doc::parse("<View></View>", &lim());
    for step in 0..300 {
        match rng.below(3) {
            0 if !items.is_empty() => {
                let i = rng.below(items.len());
                items.remove(i);
            }
            1 if items.len() > 1 => {
                let (i, j) = (rng.below(items.len()), rng.below(items.len()));
                items.swap(i, j);
            }
            _ => {
                let i = rng.below(items.len() + 1);
                items.insert(i, pieces[rng.below(pieces.len())]);
            }
        }
        let src = format!(
            "<View><Col>{}</Col><Row>{}</Row></View>",
            items.concat(),
            items.len()
        );
        let (next, patches) = doc.reparse(&src, &lim());
        assert_diff_order(&doc, &next, &patches, &format!("step {step}"));
        doc = next;
    }
}

/// Given a map where node M leaves parent P for parent Q while a new node N is
/// added after P's remaining child A, when the patches of `diff` are applied to the old map,
/// then P's children are A then N, as in the new map.
#[test]
fn a_move_to_another_parent_next_to_an_insert_round_trips() {
    // old: V[P[M, A], Q[]]  new: V[P[A, N], Q[M]]
    let old = map(&[
        (1, "V", None),
        (2, "P", Some(1)),
        (3, "M", Some(2)),
        (4, "A", Some(2)),
        (5, "Q", Some(1)),
    ]);
    let new = map(&[
        (1, "V", None),
        (2, "P", Some(1)),
        (4, "A", Some(2)),
        (6, "N", Some(2)),
        (5, "Q", Some(1)),
        (3, "M", Some(5)),
    ]);
    let patches = diff(&old, &new);
    let mut c = old.clone();
    apply(&mut c, &patches);
    assert_eq!(c.nodes[&2].children, vec![4, 6], "{patches:?}");
    assert!(same(&c, &new));
}

/// Given four keyed cards 0 1 2 3, when they are reordered to 2 3 1 0 and the
/// patches of the re-parse are applied to the old map, then the column reads 2 3 1 0.
#[test]
fn a_keyed_reorder_round_trips_through_its_moves() {
    let a = Doc::parse(&keyed_col(&[0, 1, 2, 3]), &lim());
    let (b, patches) = a.reparse(&keyed_col(&[2, 3, 1, 0]), &lim());
    let mut c = a.clone();
    apply(&mut c, &patches);
    let col = tagged(&b, "Col");
    assert_eq!(
        c.nodes[&col].children, b.nodes[&col].children,
        "{patches:?}"
    );
}

/// Length of the longest increasing run (not necessarily adjacent) of `xs`.
fn increasing_run(xs: &[usize]) -> usize {
    let mut tails: Vec<usize> = Vec::new();
    for &x in xs {
        let k = tails.partition_point(|&t| t < x);
        if k == tails.len() {
            tails.push(x);
        } else {
            tails[k] = x;
        }
    }
    tails.len()
}

fn permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for p in permutations(n - 1) {
        for i in 0..=p.len() {
            let mut q = p.clone();
            q.insert(i, n - 1);
            out.push(q);
        }
    }
    out
}

/// Given five keyed cards, when each of the 120 orders is re-parsed and its
/// patches applied to the old map, then every result equals the new map, every key keeps
/// its card's ID and the moves are as few as the order allows.
#[test]
fn every_order_of_five_keyed_cards_round_trips() {
    let start: Vec<usize> = (0..5).collect();
    let a = Doc::parse(&keyed_col(&start), &lim());
    let key_id = |d: &Doc, k: usize| {
        let key = format!("k{k}");
        d.nodes
            .values()
            .find(|n| n.prop("key") == Some(key.as_str()))
            .map(|n| n.id)
    };
    let bad: Vec<Vec<usize>> = permutations(5)
        .into_iter()
        .filter(|order| {
            let (b, patches) = a.reparse(&keyed_col(order), &lim());
            let mut c = a.clone();
            apply(&mut c, &patches);
            let kept = start.iter().all(|&k| key_id(&a, k) == key_id(&b, k));
            let moves = patches
                .iter()
                .filter(|p| matches!(p, Patch::Move { .. }))
                .count();
            let visible = patches.iter().filter(|p| p.is_visible()).count();
            !same(&c, &b) || !kept || moves != 5 - increasing_run(order) || visible != moves
        })
        .collect();
    assert!(
        bad.is_empty(),
        "{} of 120 orders differ, first {:?}",
        bad.len(),
        bad.first()
    );
}

/// A random tree over ids `1..=n` with root 1; each node picks an earlier node as parent.
fn random_tree(rng: &mut Rng, ids: &[NodeId]) -> Doc {
    let mut rows: Vec<(NodeId, &str, Option<NodeId>)> = vec![(ids[0], "R", None)];
    for (i, id) in ids.iter().enumerate().skip(1) {
        rows.push((*id, "E", Some(ids[rng.below(i)])));
    }
    map(&rows)
}

/// Given two random maps that share some IDs and place them under different
/// parents (the shape a wrap, an unwrap or a remote writer gives), when the patches of `diff`
/// are applied to the first, then the result equals the second.
#[test]
fn apply_of_diff_equals_new_for_random_maps_that_share_ids() {
    let mut rng = Rng(2026);
    let mut failures = Vec::new();
    for round in 0..300 {
        let n = 3 + rng.below(8);
        let old_ids: Vec<NodeId> = (1..=n as NodeId).collect();
        let old = random_tree(&mut rng, &old_ids);
        let mut new_ids: Vec<NodeId> = vec![1];
        for id in 2..=(n as NodeId + 3) {
            if rng.below(4) != 0 {
                new_ids.push(id);
            }
        }
        let tail = new_ids.split_off(1);
        let mut tail = tail;
        for i in (1..tail.len()).rev() {
            let j = rng.below(i + 1);
            tail.swap(i, j);
        }
        new_ids.extend(tail);
        let mut new = random_tree(&mut rng, &new_ids);
        new.next_id = new.next_id.max(old.next_id);
        let mut c = old.clone();
        apply(&mut c, &diff(&old, &new));
        if !same(&c, &new) {
            failures.push(round);
        }
    }
    assert!(
        failures.is_empty(),
        "{} of 300 rounds differ: {:?}",
        failures.len(),
        &failures[..failures.len().min(10)]
    );
}

/// Given a view streamed into an empty artifact in 3-byte chunks, when every
/// chunk's patches are replayed in order onto an empty map, then the replayed map equals the
/// artifact's map, IDs included.
#[test]
fn replaying_a_whole_stream_onto_an_empty_map_gives_the_final_map() {
    let src = r#"<View local={{ n: 1 }}><Col class="gap-2"><Heading>Title</Heading><Text>n is {local.n}</Text><Row><Badge tone="info">b</Badge><Divider /></Row></Col></View>"#;
    let mut art = Artifact::create("", lim());
    let mut replay = Doc::default();
    let bytes: Vec<usize> = (0..src.len()).step_by(3).chain([src.len()]).collect();
    for w in bytes.windows(2) {
        let patches = art.append(&src[w[0]..w[1]]);
        apply(&mut replay, &patches);
        assert!(same(&replay, art.doc()), "after {}", &src[..w[1]]);
    }
    assert_eq!(diff(art.doc(), &replay), vec![]);
}

/// The sibling just before `id` in the new map, if any.
fn previous_sibling(new: &Doc, parent: NodeId, id: NodeId) -> Option<NodeId> {
    let kids = &new.nodes[&parent].children;
    let i = kids.iter().position(|c| *c == id)?;
    i.checked_sub(1).map(|j| kids[j])
}

/// Given the keyed reorder 0 1 2 3 to 2 3 1 0, when its patches are applied one at
/// a time, then after each move the moved card sits right after its previous sibling of the
/// new order.
#[test]
fn each_move_lands_after_its_previous_new_sibling() {
    let a = Doc::parse(&keyed_col(&[0, 1, 2, 3]), &lim());
    let (b, patches) = a.reparse(&keyed_col(&[2, 3, 1, 0]), &lim());
    let mut c = a.clone();
    for p in &patches {
        apply(&mut c, std::slice::from_ref(p));
        let (id, parent) = match p {
            Patch::Move { id, parent, .. } => (*id, *parent),
            Patch::Insert {
                parent: Some(parent),
                node,
                ..
            } => (node.id, *parent),
            _ => continue,
        };
        let kids = &c.nodes[&parent].children;
        let at = kids.iter().position(|k| *k == id).expect("placed");
        match previous_sibling(&b, parent, id) {
            None => assert_eq!(at, 0, "{p:?} in {kids:?}"),
            Some(prev) => assert_eq!(
                at.checked_sub(1).map(|j| kids[j]),
                Some(prev),
                "{p:?} in {kids:?}"
            ),
        }
    }
}

/// Given the same pair of maps, when `diff` runs twice, then both patch lists are
/// equal (the order is deterministic).
#[test]
fn diff_is_deterministic() {
    let a = Doc::parse(
        r#"<View><Card key="a" tone="x" size="s">a</Card><Card key="b">b</Card><Text>t</Text></View>"#,
        &lim(),
    );
    let (b, first) = a.reparse(
        r#"<View><Text>u</Text><Card key="b" tone="y">b</Card><Card key="a" size="m" tone={t}>a</Card></View>"#,
        &lim(),
    );
    assert!(!first.is_empty());
    for _ in 0..5 {
        assert_eq!(diff(&a, &b), first);
    }
}

/// Given six keyed cards where the last four move to the front (2 3 4 5 1 0), when
/// the patches are replayed, then the replay equals the new map.
#[test]
fn moving_the_first_cards_behind_the_rest_round_trips() {
    let a = Doc::parse(&keyed_col(&[0, 1, 2, 3, 4, 5]), &lim());
    let reversed = keyed_col(&[5, 4, 3, 2, 1, 0]);
    let (r, patches) = a.reparse(&reversed, &lim());
    let mut c = a.clone();
    apply(&mut c, &patches);
    assert!(same(&c, &r), "the reverse: {patches:?}");
    let (b, patches) = a.reparse(&keyed_col(&[2, 3, 4, 5, 1, 0]), &lim());
    let mut c = a.clone();
    apply(&mut c, &patches);
    assert!(same(&c, &b), "{patches:?}");
}

/// Given a `Row` that wraps a `TextField`, when the row is unwrapped so the field
/// sits directly in the column with its ID kept, then the diff applied to the old map keeps the
/// field and drops only the row.
#[test]
fn unwrapping_keeps_the_child_out_of_the_removed_parent() {
    let old = Doc::parse(
        r#"<View><Col><Row><TextField label="a" /></Row></Col></View>"#,
        &lim(),
    );
    let (col, row, field) = (
        tagged(&old, "Col"),
        tagged(&old, "Row"),
        tagged(&old, "TextField"),
    );
    let mut new = old.clone();
    apply(
        &mut new,
        &[
            Patch::Move {
                id: field,
                parent: col,
                index: 0,
            },
            Patch::Remove { id: row },
        ],
    );
    assert!(new.nodes.contains_key(&field) && !new.nodes.contains_key(&row));
    let patches = diff(&old, &new);
    let mut check = old.clone();
    apply(&mut check, &patches);
    assert!(
        check.nodes.contains_key(&field),
        "the field was dropped with its old parent: {patches:?}"
    );
    assert!(same(&check, &new), "{patches:?}");
}
