// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Edge cases of edits and patches: overlapping matches, open elements next to edited
//! siblings, and patches that name IDs the map does not have.

mod common;

use common::{by_prop, edit, lim};
use views_ir::{Artifact, Doc, EditError, Kind, NodeData, NodeId, Patch, Span, apply};

#[test]
fn overlapping_matches_are_ambiguous() {
    let src = "<View><Text>aaa</Text></View>";
    let mut a = Artifact::create(src, lim());
    // "aa" occurs at two places in "aaa".
    assert_eq!(
        a.apply_edits(&[edit("aa", "b")]),
        Err(EditError::Ambiguous { index: 0, count: 2 })
    );
    assert_eq!(a.source(), src);
    assert_eq!(
        a.apply_edits(&[edit("aaa", "b")])
            .map(|_| a.source().to_string()),
        Ok("<View><Text>b</Text></View>".to_string())
    );
}

#[test]
fn overlapping_matches_are_all_counted() {
    let mut a = Artifact::create("<View><Text>aaaa abab ab</Text></View>", lim());
    let count = |a: &mut Artifact, find: &str| match a.apply_edits(&[edit(find, "x")]) {
        Err(EditError::Ambiguous { count, .. }) => count,
        r => panic!("{find}: {r:?}"),
    };
    assert_eq!(count(&mut a, "aa"), 3);
    assert_eq!(count(&mut a, "ab"), 3);
    // Several characters wide, so a match that starts inside another one is still found.
    let mut b = Artifact::create("<View><Text>ééé</Text></View>", lim());
    assert_eq!(count(&mut b, "éé"), 2);
    assert!(b.apply_edits(&[edit("ééé", "e")]).is_ok());
}

#[test]
fn removing_a_sibling_before_an_open_element_keeps_its_id() {
    let src = r#"<View><Col n="a"><Text>one</Text></Col><Col n="b"><Text>two</Text>"#;
    let mut a = Artifact::create(src, lim());
    let b = by_prop(a.doc(), "n", "b").id;
    let text = a.doc().nodes[&b].children.clone();
    a.apply_edits(&[edit(r#"<Col n="a"><Text>one</Text></Col>"#, "")])
        .unwrap();
    assert_eq!(by_prop(a.doc(), "n", "b").id, b);
    assert_eq!(a.doc().nodes[&b].children, text);
}

#[test]
fn inserting_a_sibling_before_an_open_element_keeps_its_id() {
    let src = r#"<View><Col n="b"><Text>two</Text>"#;
    let mut a = Artifact::create(src, lim());
    let b = by_prop(a.doc(), "n", "b").id;
    a.apply_edits(&[edit("<View>", r#"<View><Col n="a"><Text>one</Text></Col>"#)])
        .unwrap();
    assert_eq!(by_prop(a.doc(), "n", "b").id, b);
}

#[test]
fn an_open_element_without_props_keeps_its_id_by_its_children() {
    let src = "<View><Col><Text>one</Text></Col><Col><Text>two</Text>";
    let mut a = Artifact::create(src, lim());
    let open = a.doc().root_node().unwrap().children[1];
    a.apply_edits(&[edit("<Col><Text>one</Text></Col>", "")])
        .unwrap();
    assert_eq!(a.doc().root_node().unwrap().children, [open]);
    a.apply_edits(&[edit("<View>", "<View><Col><Text>new</Text></Col>")])
        .unwrap();
    assert_eq!(a.doc().root_node().unwrap().children[1], open);
}

#[test]
fn a_cut_tag_followed_by_a_same_tag_sibling_keeps_its_id_while_streaming() {
    // The open element grows into the first new node; the second only looks like it.
    let mut a = Artifact::create("<View><Col ", lim());
    let first = a.doc().root_node().unwrap().children[0];
    a.append(r#"gap="2"></Col><Col>"#);
    let kids = a.doc().root_node().unwrap().children.clone();
    assert_eq!(kids.len(), 2);
    assert_eq!(kids[0], first);
    // The same through a full reparse.
    let mut b = Artifact::create("<View><Col ", lim());
    let first = b.doc().root_node().unwrap().children[0];
    b.replace_source(r#"<View><Col gap="2"></Col><Col>"#.to_string());
    assert_eq!(b.doc().root_node().unwrap().children[0], first);
}

#[test]
fn apply_ignores_unknown_ids() {
    let d = Doc::parse("<View><Col><Text>a</Text></Col></View>", &lim());
    let col = d.nodes.values().find(|n| n.tag == "Col").unwrap().id;
    let text = d.nodes.values().find(|n| n.tag == "#text").unwrap().id;
    let node = NodeData {
        id: 50,
        kind: Kind::Element,
        tag: "Badge".into(),
        props: Default::default(),
        bindings: Default::default(),
        text: String::new(),
        span: Span::default(),
        complete: true,
    };
    let cases = [
        (
            "move of unknown id",
            Patch::Move {
                id: 99,
                parent: col,
                index: 0,
            },
        ),
        (
            "move to unknown parent",
            Patch::Move {
                id: text,
                parent: 99,
                index: 0,
            },
        ),
        (
            "move under itself",
            Patch::Move {
                id: col,
                parent: col,
                index: 0,
            },
        ),
        (
            "move under its child",
            Patch::Move {
                id: col,
                parent: text,
                index: 0,
            },
        ),
        (
            "insert under unknown parent",
            Patch::Insert {
                parent: Some(99),
                index: 0,
                node,
            },
        ),
    ];
    for (name, p) in cases {
        let mut got = d.clone();
        apply(&mut got, &[p]);
        assert_eq!(got.nodes, d.nodes, "{name}");
        assert_eq!(got.root, d.root, "{name}");
    }
}

/// IDs of the root's children after `prev` grows into `next`, by a reparse and by appending.
fn grown_ids(prev: &str, next: &str) -> (Vec<NodeId>, Vec<NodeId>, Vec<NodeId>) {
    let kids = |d: &Doc| d.root_node().unwrap().children.clone();
    let old = Doc::parse(prev, &lim());
    let (re, _) = old.reparse(next, &lim());
    let mut a = Artifact::create(prev, lim());
    a.append(&next[prev.len()..]);
    (kids(&old), kids(&re), kids(a.doc()))
}

#[test]
fn a_cut_tag_whose_value_a_later_attribute_changes_keeps_its_id() {
    for next in [
        r#"<View><Col a="1" a="2"><Text>x</Text></Col><Col a="1""#,
        r#"<View><Col a="1" a="2"><Text>x</Text></Col><Col a="1"><Text>y</Text></Col></View>"#,
        r#"<View><Col a="1" a={x}><Text>x</Text></Col><Col a="1""#,
    ] {
        let (old, re, app) = grown_ids(r#"<View><Col a="1""#, next);
        assert_eq!(re[0], old[0], "reparse: {next}");
        assert_eq!(app, re, "append and reparse differ: {next}");
    }
}

#[test]
fn removing_an_identical_finished_sibling_keeps_the_open_ones_id() {
    for (src, after) in [
        (
            "<View><Col><Text>a</Text></Col><Col><Text>a</Text>",
            "<View><Col><Text>a</Text>",
        ),
        ("<View><Text>a</Text><Text>a", "<View><Text>a"),
    ] {
        let d = Doc::parse(src, &lim());
        let open = d.root_node().unwrap().children[1];
        let (re, _) = d.reparse(after, &lim());
        assert_eq!(re.root_node().unwrap().children, [open], "{src}");
    }
}

#[test]
fn a_keyed_sibling_keeps_an_open_element_on_its_side() {
    // A sibling added before a keyed one does not take the ID of the open element after it.
    for (src, after) in [
        (
            r#"<View><Col key="a"></Col><Col>"#,
            r#"<View><Col></Col><Col key="a"></Col><Col>"#,
        ),
        (
            r#"<View><Column key="id" /><Column k"#,
            r#"<View><Column /><Column key="id" /><Column k"#,
        ),
        (
            r#"<View><Row key="a"><Text>x</Text></Row><Row><Text>y</Text>"#,
            r#"<View><Row><Text>y</Text></Row><Row key="a"><Text>x</Text></Row><Row><Text>y</Text>"#,
        ),
    ] {
        let d = Doc::parse(src, &lim());
        let old = d.root_node().unwrap().children.clone();
        let (re, _) = d.reparse(after, &lim());
        let new = re.root_node().unwrap().children.clone();
        assert_eq!(new.len(), 3, "{after}");
        assert!(
            !old.contains(&new[0]),
            "the added sibling took an old ID: {after}"
        );
        assert_eq!(&new[1..], &old[..], "{after}");
    }
}

#[test]
fn an_unkeyed_sibling_still_follows_keyed_ones_that_swap() {
    // Keyed siblings that swap places leave the unkeyed one between them its ID.
    let src = r#"<View><Col key="a"></Col><Text>x</Text><Col key="b"></Col></View>"#;
    let after = r#"<View><Col key="b"></Col><Text>x</Text><Col key="a"></Col></View>"#;
    let d = Doc::parse(src, &lim());
    let old = d.root_node().unwrap().children.clone();
    let (re, _) = d.reparse(after, &lim());
    let new = re.root_node().unwrap().children.clone();
    assert_eq!(new, [old[2], old[1], old[0]]);
}

#[test]
fn a_finished_sibling_that_moves_past_a_keyed_one_keeps_its_id() {
    let src = r#"<View><Col><Text>a</Text></Col><Row key="k" /><Col><Text>b</Text></Col><Col><Text>c</Text></Col></View>"#;
    let after = r#"<View><Col><Text>b</Text></Col><Col><Text>x</Text></Col><Row key="k" /><Col><Text>a</Text></Col></View>"#;
    let d = Doc::parse(src, &lim());
    let old = d.root_node().unwrap().children.clone();
    let (re, _) = d.reparse(after, &lim());
    let new = re.root_node().unwrap().children.clone();
    assert_eq!(new[0], old[2], "b keeps its ID");
    assert_eq!(new[2], old[1], "the keyed Row keeps its ID");
    assert_eq!(
        new[3], old[0],
        "a keeps its ID after moving past the keyed Row"
    );

    let src = r#"<View><Row><Text>t0</Text></Row><Row key="k1"><Text>t1</Text></Row><Row><Text>t2</Text></Row><Row><Text>t3</Text></Row><Row key="k4""#;
    let after = r#"<View><Row key="k1"><Text>t1</Text></Row><Row><Text>t2</Text></Row><Row><Text>t0</Text></Row><Row><Text>t3</Text></Row></View>"#;
    let d = Doc::parse(src, &lim());
    let old = d.root_node().unwrap().children.clone();
    let (re, _) = d.reparse(after, &lim());
    let new = re.root_node().unwrap().children.clone();
    assert_eq!(new, [old[1], old[2], old[0], old[3]]);
}

#[test]
fn an_open_element_does_not_take_a_finished_sibling_that_moved() {
    // `a` moves past the keyed `Col`; the open `Col` must not take its ID.
    let src = r#"<View><Col><Text>a</Text></Col><Col><Text>b</Text></Col><Col key="k"></Col><Col>"#;
    let after = r#"<View><Col><Text>b</Text></Col><Col></Col><Col key="k"></Col><Col><Text>a</Text></Col></View>"#;
    let d = Doc::parse(src, &lim());
    let old = d.root_node().unwrap().children.clone();
    let (re, _) = d.reparse(after, &lim());
    let new = re.root_node().unwrap().children.clone();
    assert_eq!(new[0], old[1], "b");
    assert_eq!(new[2], old[2], "the keyed Col");
    assert_eq!(new[3], old[0], "a keeps its ID");
    assert_eq!(
        re.nodes[&new[3]].children, d.nodes[&old[0]].children,
        "and so does its text"
    );
}

#[test]
fn growing_next_to_a_keyed_sibling_keeps_every_id_in_place() {
    for (prev, next) in [
        (
            r#"<View><Row key="q" /><Col></Col><Col>"#,
            r#"<View><Row key="q" /><Col></Col><Col></Col><Col>"#,
        ),
        (
            r#"<View><Row key="q" /><Col><Text>c</Text></Col><Col><Text>c</Te"#,
            r#"<View><Row key="q" /><Col><Text>c</Text></Col><Col><Text>c</Text></Col><Col><Text>c</"#,
        ),
        (
            r#"<View><Col></Col><Row key="q" /><Col>"#,
            r#"<View><Col></Col><Row key="q" /><Col></Col><Col>"#,
        ),
        (
            r#"<View><Col><Text>c</Text></Col><Row key="q" /><Col><Text>c</Te"#,
            r#"<View><Col><Text>c</Text></Col><Row key="q" /><Col><Text>c</Text></Col><Col><Text>c</"#,
        ),
    ] {
        let (old, re, app) = grown_ids(prev, next);
        assert_eq!(&re[..old.len()], &old[..], "reparse: {next}");
        assert_eq!(app, re, "append and reparse differ: {next}");
    }
}

#[test]
fn finished_siblings_that_swap_after_a_keyed_one_keep_their_ids() {
    let src = r#"<View><Col></Col><Col key="k1"><Text>x</Text></Col><Col><Text>x</Text><Text>a</Text></Col><Col><Text>c</Text><Text>c</Text></Col><Col "#;
    let after = r#"<View><Col></Col><Col key="k1"><Text>x</Text></Col><Col><Text>c</Text><Text>c</Text></Col><Col><Text>x</Text><Text>a</Text></Col><Col /></View>"#;
    let d = Doc::parse(src, &lim());
    let old = d.root_node().unwrap().children.clone();
    let (re, _) = d.reparse(after, &lim());
    let new = re.root_node().unwrap().children.clone();
    assert_eq!(&new[..2], &old[..2]);
    assert_eq!(new[2], old[3], "the Col with c, c");
    assert_eq!(new[3], old[2], "the Col with x, a");
    assert_eq!(re.nodes[&new[3]].children, d.nodes[&old[2]].children);
}
