// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Siblings that moved: a finished subtree whose content did not change keeps its ID in any
//! new order and arrives as a move, never as rewritten content or a remove and an insert.

use views_ir::{Doc, Limits, NodeId, Patch, apply};

fn lim() -> Limits {
    Limits::default()
}

/// Small deterministic generator, so the tests repeat exactly.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// The ID of the element whose `n` prop is `label`.
fn by_n(d: &Doc, label: &str) -> NodeId {
    d.nodes
        .values()
        .find(|n| n.prop("n") == Some(label))
        .unwrap_or_else(|| panic!("no n={label}"))
        .id
}

/// The elements that hold a text child equal to `text`.
fn holding(d: &Doc, text: &str) -> Vec<NodeId> {
    d.preorder()
        .into_iter()
        .filter(|id| d.nodes[id].children.iter().any(|c| d.nodes[c].text == text))
        .collect()
}

fn count(patches: &[Patch], f: impl Fn(&Patch) -> bool) -> usize {
    patches.iter().filter(|p| f(p)).count()
}

fn is_move(p: &Patch) -> bool {
    matches!(p, Patch::Move { .. })
}

fn is_remove(p: &Patch) -> bool {
    matches!(p, Patch::Remove { .. })
}

fn replays(old: &Doc, patches: &[Patch], new: &Doc) {
    let mut check = old.clone();
    apply(&mut check, patches);
    assert_eq!(check.nodes, new.nodes);
    assert_eq!(check.root, new.root);
}

/// Length of the longest strictly increasing subsequence.
fn lis_len(xs: &[usize]) -> usize {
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

fn cards(order: &[usize]) -> String {
    let body: String = order
        .iter()
        .map(|i| format!("<Card n=\"c{i}\"><Text>body {i}</Text></Card>"))
        .collect();
    format!("<View><Col>{body}</Col></View>")
}

/// Given `[Card x, Divider, Card y]`, when the source swaps the cards around the divider,
/// then each card keeps its own ID and arrives as a move, with no content patch.
#[test]
fn a_swap_across_a_fixed_sibling_moves_the_cards_with_their_content() {
    let src = |x: &str, y: &str| {
        format!("<View><Col><Card>{x}</Card><Divider /><Card>{y}</Card></Col></View>")
    };
    let a = Doc::parse(&src("x", "y"), &lim());
    let (b, patches) = a.reparse(&src("y", "x"), &lim());
    assert_eq!(holding(&a, "x"), holding(&b, "x"), "card x");
    assert_eq!(holding(&a, "y"), holding(&b, "y"), "card y");
    let texts = count(&patches, |p| matches!(p, Patch::SetText { .. }));
    assert_eq!(texts, 0, "{patches:?}");
    assert!(count(&patches, is_move) >= 1, "{patches:?}");
    replays(&a, &patches, &b);
}

/// Given four distinct cards, when the source reverses them, then every card keeps its own
/// ID, nothing is removed or inserted and the visible patches are moves only.
#[test]
fn reversing_four_distinct_cards_keeps_every_card_with_its_content() {
    let a = Doc::parse(&cards(&[0, 1, 2, 3]), &lim());
    let (b, patches) = a.reparse(&cards(&[3, 2, 1, 0]), &lim());
    for i in 0..4 {
        let l = format!("c{i}");
        assert_eq!(by_n(&a, &l), by_n(&b, &l), "{l}: {patches:?}");
    }
    let visible: Vec<&Patch> = patches.iter().filter(|p| p.is_visible()).collect();
    assert!(visible.iter().all(|p| is_move(p)), "{visible:?}");
    assert_eq!(visible.len(), 3, "{visible:?}");
    replays(&a, &patches, &b);
}

/// Given eight distinct cards, when they are put in random orders many times, then every
/// card keeps its own ID, the number of moves is eight minus the longest increasing run of
/// old places, nothing is removed, and the patches replay to the new map.
#[test]
fn random_orders_of_distinct_cards_keep_every_id() {
    let mut rng = Rng(0x5eed_0008);
    let mut order: Vec<usize> = (0..8).collect();
    let mut doc = Doc::parse(&cards(&order), &lim());
    let ids: Vec<NodeId> = (0..8).map(|i| by_n(&doc, &format!("c{i}"))).collect();
    for round in 0..200 {
        let mut next = order.clone();
        for i in (1..next.len()).rev() {
            next.swap(i, rng.below(i + 1));
        }
        let (b, patches) = doc.reparse(&cards(&next), &lim());
        for (i, id) in ids.iter().enumerate() {
            let now = by_n(&b, &format!("c{i}"));
            assert_eq!(now, *id, "round {round}: {order:?} to {next:?}, card {i}");
        }
        let old_places: Vec<usize> = next
            .iter()
            .map(|c| order.iter().position(|o| o == c).unwrap())
            .collect();
        assert_eq!(count(&patches, is_move), 8 - lis_len(&old_places));
        assert_eq!(count(&patches, is_remove), 0);
        replays(&doc, &patches, &b);
        doc = b;
        order = next;
    }
}

/// Given identical twins among distinct cards, when the distinct cards move around them,
/// then the twins keep their order and IDs and every distinct card keeps its own.
#[test]
fn identical_twins_keep_their_order_while_others_move() {
    let src = |order: &[&str]| {
        let body: String = order
            .iter()
            .map(|t| format!("<Card><Text>{t}</Text></Card>"))
            .collect();
        format!("<View><Col>{body}</Col></View>")
    };
    let a = Doc::parse(&src(&["x", "t", "y", "t", "z"]), &lim());
    let (b, patches) = a.reparse(&src(&["z", "t", "y", "x", "t"]), &lim());
    for t in ["x", "y", "z"] {
        assert_eq!(holding(&a, t), holding(&b, t), "{t}");
    }
    assert_eq!(holding(&a, "t"), holding(&b, "t"), "twins in order");
    assert_eq!(count(&patches, |p| matches!(p, Patch::SetText { .. })), 0);
    replays(&a, &patches, &b);
}

/// Given distinct cards where one also changes its text while the others are reversed, when
/// re-parsed, then the unchanged cards keep their IDs and the patches replay.
#[test]
fn moved_cards_keep_their_ids_beside_an_edited_one() {
    let src = |order: &[&str]| {
        let body: String = order
            .iter()
            .map(|t| format!("<Card><Text>{t}</Text></Card>"))
            .collect();
        format!("<View><Col>{body}</Col></View>")
    };
    let a = Doc::parse(&src(&["a", "b", "c", "d"]), &lim());
    let (b, patches) = a.reparse(&src(&["d", "c", "b", "A"]), &lim());
    for t in ["b", "c", "d"] {
        assert_eq!(holding(&a, t), holding(&b, t), "{t}");
    }
    replays(&a, &patches, &b);
}

/// Given same-tag siblings where one is edited into a copy of another, when re-parsed, then
/// every node keeps its ID in place: one text change, no move, nothing removed or inserted.
#[test]
fn a_sibling_edited_into_a_copy_of_another_keeps_its_place() {
    let src = |order: &[&str]| {
        let body: String = order
            .iter()
            .map(|t| format!("<Card><Text>{t}</Text></Card>"))
            .collect();
        format!("<View><Col>{body}</Col></View>")
    };
    for (before, after) in [
        (&["a", "b", "a"][..], &["a", "a", "a"][..]),
        (&["b", "a", "a"], &["a", "a", "a"]),
        (&["a", "b", "a", "a"], &["a", "a", "a", "a"]),
        (&["a", "a", "b"], &["a", "a", "a"]),
    ] {
        let a = Doc::parse(&src(before), &lim());
        let (b, patches) = a.reparse(&src(after), &lim());
        assert_eq!(a.preorder(), b.preorder(), "{before:?}: {patches:?}");
        let visible: Vec<&Patch> = patches.iter().filter(|p| p.is_visible()).collect();
        assert_eq!(visible.len(), 1, "{before:?}: {visible:?}");
        assert!(
            matches!(visible[0], Patch::SetText { .. } | Patch::SetProp { .. }),
            "{before:?}: {visible:?}"
        );
        replays(&a, &patches, &b);
    }
}
