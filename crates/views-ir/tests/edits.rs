// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Find-and-replace edits, whole-source replacement and the patches they produce.

mod common;

use std::collections::BTreeSet;

use common::{Rng, assert_well_formed, by_prop, edit, ids_by_label, labelled, lim, shape, state};

use views_ir::{
    Artifact, Doc, Edit, EditError, Kind, Node, NodeId, Patch, apply, apply_edits_prefix,
};

#[test]
fn every_edit_error_leaves_the_artifact_untouched() {
    let src = r#"<View><Text id="a">one</Text><Text id="b">two</Text></View>"#;
    let small = lim().with_max_source(src.len() + 4);
    let mut a = Artifact::create(src, small);
    let before = state(&a);
    let cases: Vec<(Vec<Edit>, EditError)> = vec![
        (vec![edit("", "x")], EditError::Empty { index: 0 }),
        (
            vec![edit("one", "1"), edit("", "")],
            EditError::Empty { index: 1 },
        ),
        (
            vec![edit("one", "1"), edit("one", "2")],
            EditError::NotFound { index: 1 },
        ),
        (
            vec![edit("Text", "Label")],
            EditError::Ambiguous { index: 0, count: 4 },
        ),
        (
            vec![edit("one", "two"), edit("two", "x")],
            EditError::Ambiguous { index: 1, count: 2 },
        ),
        (
            vec![edit("one", "one-and-more")],
            EditError::TooLarge {
                bytes: src.len() + 9,
            },
        ),
        // The first failing edit is the one reported.
        (
            vec![edit("nope", "x"), edit("", "x"), edit("Text", "x")],
            EditError::NotFound { index: 0 },
        ),
    ];
    for (edits, want) in cases {
        assert_eq!(a.apply_edits(&edits), Err(want), "{edits:?}");
        assert_eq!(state(&a), before, "{edits:?}");
    }
    // Still usable afterwards.
    a.apply_edits(&[edit("one", "uno")]).unwrap();
    assert_eq!(a.source(), src.replace("one", "uno"));
}

#[test]
fn ambiguity_is_judged_against_the_text_after_earlier_edits() {
    let mut a = Artifact::create("<View><Text>aa</Text><Text>bb</Text></View>", lim());
    // "bb" is unique at the start, but not once the first edit has run.
    assert_eq!(
        a.apply_edits(&[edit("aa", "bb"), edit("bb", "cc")]),
        Err(EditError::Ambiguous { index: 1, count: 2 })
    );
    // "<Text>" is ambiguous at the start, but unique once the first edit has run.
    a.apply_edits(&[edit("<Text>aa</Text>", ""), edit("<Text>", "<Text bold>")])
        .unwrap();
    assert_eq!(a.source(), "<View><Text bold>bb</Text></View>");
    // A later edit may match text an earlier edit wrote, and may undo it.
    let v = a.version();
    let patches = a
        .apply_edits(&[edit("bold", "italic"), edit(" italic", " bold")])
        .unwrap();
    assert_eq!(a.source(), "<View><Text bold>bb</Text></View>");
    assert_eq!(patches, vec![]);
    assert_eq!(a.version(), v + 1);
}

#[test]
fn the_source_limit_is_inclusive_and_checked_on_the_final_text_only() {
    let src = "<View><Text>abc</Text></View>";
    let small = lim().with_max_source(src.len() + 2);
    let mut a = Artifact::create(src, small);
    // Exactly at the limit is allowed.
    a.apply_edits(&[edit("abc", "abcde")]).unwrap();
    assert_eq!(a.source().len(), small.max_source);
    assert!(a.doc().diagnostics.is_empty());
    assert_eq!(
        a.apply_edits(&[edit("abcde", "abcdef")]),
        Err(EditError::TooLarge {
            bytes: small.max_source + 1
        })
    );
    // Too long in the middle of the list, short enough at the end.
    a.apply_edits(&[edit("abcde", &"x".repeat(500)), edit(&"x".repeat(500), "y")])
        .unwrap();
    assert_eq!(a.source(), "<View><Text>y</Text></View>");
}

#[test]
fn an_edit_can_shrink_an_oversized_source_back_under_the_limit() {
    let small = lim().with_max_source(40);
    // Sent whole, not streamed: streaming would keep only the first 40 bytes.
    let mut a = Artifact::create(
        "<View><Text>one</Text><Text>two</Text><Text>three</Text></View>",
        small,
    );
    assert!(a.source().len() > small.max_source);
    assert!(a.doc().diagnostics.iter().any(|d| d.code == "limit-source"));
    let before = state(&a);
    // Still too long: refused, with the size it would have.
    assert_eq!(
        a.apply_edits(&[edit("three", "3")]),
        Err(EditError::TooLarge {
            bytes: before.0.len() - 4
        })
    );
    assert_eq!(state(&a), before);
    a.apply_edits(&[edit("<Text>two</Text><Text>three</Text>", "")])
        .unwrap();
    assert_eq!(a.source(), "<View><Text>one</Text></View>");
    assert_eq!(a.doc().diagnostics, vec![]);
    assert_eq!(shape(a.doc()), shape(&Doc::parse(a.source(), &small)));
}

#[test]
fn edits_match_whole_characters_and_exact_whitespace() {
    let src = "<View>\n  <Text>caf\u{e9} \u{1f600} na\u{ef}ve</Text>\n</View>";
    let mut a = Artifact::create(src, lim());
    let text = a
        .doc()
        .nodes
        .values()
        .find(|n| n.kind == Kind::Text)
        .unwrap()
        .id;
    assert_eq!(
        a.apply_edits(&[edit("\n <Text>", "")]),
        Err(EditError::NotFound { index: 0 })
    );
    let patches = a
        .apply_edits(&[
            edit("\u{1f600}", "\u{e9}\u{e9}"),
            edit("\n  <Text>", "<Text>"),
        ])
        .unwrap();
    assert_eq!(
        a.source(),
        "<View><Text>caf\u{e9} \u{e9}\u{e9} na\u{ef}ve</Text>\n</View>"
    );
    assert!(patches.contains(&Patch::SetText {
        id: text,
        text: "caf\u{e9} \u{e9}\u{e9} na\u{ef}ve".into()
    }));
    assert_eq!(
        a.apply_edits(&[edit("\u{e9}", "e")]),
        Err(EditError::Ambiguous { index: 0, count: 3 })
    );
}

#[test]
fn no_edits_and_no_op_edits_give_no_patches() {
    let src = r#"<View><Col><Text>a</Text><Slider min={1} /></Col>"#;
    let mut a = Artifact::create(src, lim());
    let doc = a.doc().clone();
    assert_eq!(a.apply_edits(&[]), Ok(vec![]));
    assert_eq!(a.apply_edits(&[edit("Slider", "Slider")]), Ok(vec![]));
    assert_eq!(a.replace_source(src.to_string()), vec![]);
    assert_eq!(a.doc(), &doc);
    assert_eq!(a.source(), src);
    assert_eq!(a.full_reparses(), 0, "an unchanged source is not re-parsed");
}

#[test]
fn emptying_and_refilling_the_source_never_reuses_an_id() {
    let src = r#"<View><Col><Text>a</Text><Badge tone="info">b</Badge></Col></View>"#;
    let mut a = Artifact::create(src, lim());
    let first: BTreeSet<NodeId> = a.doc().nodes.keys().copied().collect();
    let root = a.doc().root.unwrap();
    let patches = a.apply_edits(&[edit(src, "")]).unwrap();
    assert_eq!(patches, vec![Patch::Remove { id: root }]);
    assert!(a.doc().is_empty());
    assert_eq!(a.doc().root, None);
    assert_eq!(a.source(), "");
    // Nothing can be found in an empty source.
    assert_eq!(
        a.apply_edits(&[edit("x", "y")]),
        Err(EditError::NotFound { index: 0 })
    );

    let patches = a.replace_source(src.to_string());
    let second: BTreeSet<NodeId> = a.doc().nodes.keys().copied().collect();
    assert_eq!(second.len(), first.len());
    assert!(first.is_disjoint(&second), "{first:?} {second:?}");
    assert!(patches.iter().all(|p| matches!(p, Patch::Insert { .. })));
    let mut replay = Doc::default();
    apply(&mut replay, &patches);
    assert_eq!(replay.nodes, a.doc().nodes);
    assert_eq!(replay.root, a.doc().root);
    assert_eq!(shape(a.doc()), shape(&Doc::parse(src, &lim())));
}

#[test]
fn changing_the_root_tag_replaces_the_whole_tree() {
    let mut a = Artifact::create("<View><Text>a</Text></View>", lim());
    let old = a.doc().clone();
    let patches = a.replace_source("<Col><Text>a</Text></Col>".to_string());
    assert_eq!(
        patches[0],
        Patch::Remove {
            id: old.root.unwrap()
        }
    );
    assert!(a.doc().nodes.keys().all(|id| !old.nodes.contains_key(id)));
    let mut replay = old.clone();
    apply(&mut replay, &patches);
    assert_eq!(replay.nodes, a.doc().nodes);
    assert_eq!(replay.root, a.doc().root);
    assert_well_formed(&replay, "root swap");
}

#[test]
fn replace_source_keeps_matching_ids_across_a_rewrite() {
    let before = r#"<View>
  <Col>
    <Heading>Title</Heading>
    <Slider name="s" min={1} max={5} />
    <Text name="t">Body {shared.n} end</Text>
  </Col>
</View>"#;
    let after = r#"<View shared={{ n: 1 }}>
  <Col class="gap-2">
    <Badge>new</Badge>
    <Heading>Title</Heading>
    <Slider name="s" min={1} max={9} />
    <Text name="t">Body {shared.n} end!</Text>
  </Col>
</View>"#;
    let mut a = Artifact::create(before, lim());
    let old = a.doc().clone();
    let id = |d: &Doc, tag: &str| d.nodes.values().find(|n| n.tag == tag).unwrap().id;
    let patches = a.replace_source(after.to_string());
    for tag in ["View", "Col", "Heading", "Slider", "Text", "#expr"] {
        assert_eq!(id(a.doc(), tag), id(&old, tag), "{tag}");
    }
    assert!(!old.nodes.contains_key(&id(a.doc(), "Badge")));
    assert!(!patches.iter().any(|p| matches!(p, Patch::Remove { .. })));
    assert_eq!(a.full_reparses(), 1);
    let mut replay = old;
    apply(&mut replay, &patches);
    assert_eq!(replay.nodes, a.doc().nodes);
    assert_eq!(shape(a.doc()), shape(&Doc::parse(after, &lim())));
}

#[test]
fn editing_one_element_changes_only_that_element() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for round in 0..40 {
        let count = 2 + rng.below(40);
        let src = labelled(&mut rng, count);
        let mut a = Artifact::create(&src, lim());
        let labels = ids_by_label(a.doc());
        assert_eq!(labels.len(), count, "{src}");
        for step in 0..6 {
            let k = rng.below(count);
            let from = by_prop(a.doc(), "n", &k.to_string())
                .prop("t")
                .unwrap()
                .to_string();
            let to = format!("v{k}{}", ["a", "b", "longer value"][step % 3]);
            let old = a.doc().clone();
            let patches = a.apply_edits(&[edit(&from, &to)]).unwrap();
            assert_eq!(ids_by_label(a.doc()), labels, "round {round}: {src}");
            let visible: Vec<&Patch> = patches.iter().filter(|p| p.is_visible()).collect();
            if from == to {
                assert!(visible.is_empty());
            } else {
                assert_eq!(
                    visible,
                    vec![&Patch::SetProp {
                        id: labels[&k.to_string()],
                        name: "t".into(),
                        value: Some(views_ir::PropValue::Lit { value: to.clone() }),
                    }],
                    "round {round}: {src}"
                );
            }
            let mut replay = old;
            apply(&mut replay, &patches);
            assert_eq!(replay.nodes, a.doc().nodes);
            assert_eq!(shape(a.doc()), shape(&Doc::parse(a.source(), &lim())));
        }
    }
}

#[test]
fn removing_or_adding_one_element_keeps_every_other_id() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    for round in 0..40 {
        let count = 3 + rng.below(30);
        let src = labelled(&mut rng, count);
        let mut a = Artifact::create(&src, lim());
        let labels = ids_by_label(a.doc());
        // Remove one leaf element, then put it back.
        let leaves: Vec<Node> = a
            .doc()
            .nodes
            .values()
            .filter(|n| n.kind == Kind::Element && n.parent.is_some())
            .filter(|n| {
                n.children
                    .iter()
                    .all(|c| a.doc().nodes[c].kind != Kind::Element)
            })
            .cloned()
            .collect();
        let leaf = &leaves[rng.below(leaves.len())];
        let label = leaf.prop("n").unwrap().to_string();
        let text = src[leaf.span.start..leaf.span.end].to_string();
        let patches = a.apply_edits(&[edit(&text, "")]).unwrap();
        assert_eq!(
            patches
                .iter()
                .filter(|p| p.is_visible())
                .collect::<Vec<_>>(),
            vec![&Patch::Remove { id: leaf.id }],
            "round {round}: {src}"
        );
        let mut want = labels.clone();
        want.remove(&label);
        assert_eq!(ids_by_label(a.doc()), want, "round {round}: {src}");

        let patches = a.replace_source(src.clone());
        let now = ids_by_label(a.doc());
        for (l, id) in &want {
            assert_eq!(now[l], *id, "round {round}: {src}");
        }
        assert!(now[&label] > *labels.values().max().unwrap(), "fresh ID");
        assert!(
            !patches
                .iter()
                .any(|p| matches!(p, Patch::Remove { .. } | Patch::Move { .. })),
            "round {round}: {patches:?}"
        );
    }
}

#[test]
fn a_large_source_takes_many_edits() {
    let rows: String = (0..600)
        .map(|i| format!("<Text n=\"{i}\">row {i};</Text>"))
        .collect();
    let src = format!("<View><Col>{rows}</Col></View>");
    let mut a = Artifact::create(&src, lim());
    let labels = ids_by_label(a.doc());
    let edits: Vec<Edit> = (0..600)
        .rev()
        .step_by(7)
        .map(|i| edit(&format!("row {i};"), &format!("line {i};")))
        .collect();
    let patches = a.apply_edits(&edits).unwrap();
    assert_eq!(
        patches.iter().filter(|p| p.is_visible()).count(),
        edits.len()
    );
    assert!(patches.iter().all(|p| !matches!(
        p,
        Patch::Insert { .. } | Patch::Remove { .. } | Patch::Move { .. }
    )));
    assert_eq!(ids_by_label(a.doc()), labels);
    assert_eq!(a.full_reparses(), 1);
    assert_eq!(a.version(), 2);
}

#[test]
fn edit_errors_serialize_as_the_contract_describes() {
    let json = |e: EditError| serde_json::to_string(&e).unwrap();
    assert_eq!(
        json(EditError::NotFound { index: 2 }),
        r#"{"error":"not_found","index":2}"#
    );
    assert_eq!(
        json(EditError::Ambiguous { index: 1, count: 3 }),
        r#"{"error":"ambiguous","index":1,"count":3}"#
    );
    assert_eq!(
        json(EditError::Empty { index: 0 }),
        r#"{"error":"empty","index":0}"#
    );
    assert_eq!(
        json(EditError::TooLarge { bytes: 9 }),
        r#"{"error":"too_large","bytes":9}"#
    );
    let e: Edit =
        serde_json::from_str(r#"{ "find": "max={500}", "replace": "max={1000}" }"#).unwrap();
    assert_eq!(e, edit("max={500}", "max={1000}"));
}

#[test]
fn a_prefix_of_edits_applies_as_far_as_each_matches_once() {
    let e = |f: &str, r: &str| Edit::new(f, r);
    let src = "aa b c";
    assert_eq!(apply_edits_prefix(src, &[]), (src.to_string(), 0));
    assert_eq!(
        apply_edits_prefix(src, &[e("b", "x"), e("c", "y")]),
        ("aa x y".to_string(), 2)
    );
    // Stops at an edit that matches twice (overlapping too), nowhere, or finds nothing.
    for stop in [e("a", "z"), e("q", "z"), e("", "z")] {
        assert_eq!(
            apply_edits_prefix(src, &[e("b", "x"), stop, e("c", "y")]),
            ("aa x c".to_string(), 1)
        );
    }
    assert_eq!(apply_edits_prefix("aaa", &[e("aa", "b")]).1, 0);
    assert_eq!(apply_edits_prefix("", &[e("", "b")]), (String::new(), 0));
    // The same matching as apply_edits.
    let mut a = Artifact::create(src, lim());
    a.apply_edits(&[e("b", "x"), e("c", "y")]).unwrap();
    assert_eq!(a.source(), "aa x y");
}
