// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Random source changes through edits and whole-source replacement.

mod common;

use std::collections::BTreeSet;

use common::{Rng, assert_well_formed, edit, lim, shape};
use views_ir::{Artifact, Doc, EditError, Limits, NodeId, Patch, apply, diff};

/// Text that is close to markup: random cuts and splices of it stress the never-failing
/// parser through the edit path.
const SOUP: &[&str] = &[
    "<View>",
    "</View>",
    "<Col>",
    "</Col>",
    "<Text>",
    "</Text>",
    "<Card key=\"k\">",
    "<Card key={i}>",
    "</Card>",
    "<Divider />",
    "<Slider min={1} max={a > b ? 1 : 2} />",
    "{shared.x}",
    "{",
    "}",
    "<",
    ">",
    "/>",
    "\"",
    "plain words ",
    "caf\u{e9} \u{1f600}",
    "<!-- note -->",
    "\n  ",
    " label=\"x\"",
];

fn soup(rng: &mut Rng, pieces: usize) -> String {
    let mut s = String::from("<View><Col>");
    for _ in 0..pieces {
        s.push_str(SOUP[rng.below(SOUP.len())]);
    }
    s
}

fn boundary(s: &str, rng: &mut Rng) -> usize {
    let mut i = rng.below(s.len() + 1);
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// One random change to the source: splice, cut, grow, truncate, rewrite or empty.
fn mutate(src: &str, rng: &mut Rng) -> String {
    let piece = SOUP[rng.below(SOUP.len())];
    let (mut i, mut j) = (boundary(src, rng), boundary(src, rng));
    if i > j {
        std::mem::swap(&mut i, &mut j);
    }
    match rng.below(8) {
        0 => format!("{}{piece}{}", &src[..i], &src[i..]),
        1 => format!("{}{}", &src[..i], &src[j..]),
        2 => format!("{}{piece}{}", &src[..i], &src[j..]),
        3 => format!("{src}{piece}"),
        4 => src[..i].to_string(),
        5 => {
            let pieces = 1 + rng.below(12);
            soup(rng, pieces)
        }
        6 => String::new(),
        _ => format!("{}{}{}", &src[..i], &src[i..j], &src[i..]),
    }
}

fn run_random_changes(seed: u64, limits: Limits, steps: usize) {
    let mut rng = Rng(seed);
    let start = soup(&mut rng, 10);
    let mut art = Artifact::create(&start, limits);
    let mut reference = Doc::parse(&start, &limits);
    assert_eq!(art.doc(), &reference);
    let mut seen: BTreeSet<NodeId> = reference.nodes.keys().copied().collect();
    for step in 0..steps {
        let next = mutate(art.source(), &mut rng);
        let what = format!("seed {seed} step {step}: {:?} -> {next:?}", art.source());
        let old = art.doc().clone();
        let version = art.version();
        // Half the changes go in as one whole-source edit, half as a replaced source.
        let as_edit = rng.below(2) == 0 && !art.source().is_empty();
        let patches = if as_edit {
            match art.apply_edits(&[edit(art.source(), &next)]) {
                Ok(p) => p,
                Err(e) => {
                    assert_eq!(e, EditError::TooLarge { bytes: next.len() }, "{what}");
                    assert!(next.len() > limits.max_source, "{what}");
                    assert_eq!(art.doc(), &old, "{what}");
                    assert_eq!(art.version(), version, "{what}");
                    continue;
                }
            }
        } else {
            art.replace_source(next.clone())
        };
        assert_eq!(art.source(), next, "{what}");
        assert_eq!(art.version(), version + 1, "{what}");

        // The same map and patches as a full re-parse aligned against the previous map.
        let (want, want_patches) = reference.reparse(&next, &limits);
        assert_eq!(art.doc(), &want, "{what}");
        assert_eq!(patches, want_patches, "{what}");
        reference = want;

        // Replaying the patches on the old map gives the new one.
        let mut replay = old.clone();
        apply(&mut replay, &patches);
        assert_eq!(replay.nodes, art.doc().nodes, "{what}");
        assert_eq!(replay.root, art.doc().root, "{what}");
        assert_well_formed(art.doc(), &what);

        // Apart from IDs it is what a fresh parse gives, diagnostics included.
        let fresh = Doc::parse(&next, &limits);
        assert_eq!(shape(art.doc()), shape(&fresh), "{what}");
        assert_eq!(art.doc().diagnostics, fresh.diagnostics, "{what}");
        assert_eq!(diff(art.doc(), art.doc()), vec![], "{what}");

        // IDs are never reused: an inserted node has an ID no earlier map ever held.
        assert!(art.doc().next_id >= old.next_id, "{what}");
        for p in &patches {
            if let Patch::Insert { node, .. } = p {
                assert!(seen.insert(node.id), "ID {} reused: {what}", node.id);
            }
        }
        // Removes name only the top of a removed subtree, and never a node that stays.
        for p in &patches {
            if let Patch::Remove { id } = p {
                assert!(old.nodes.contains_key(id), "{what}");
                assert!(!art.doc().nodes.contains_key(id), "{what}");
            }
        }
    }
}

#[test]
fn random_changes_match_a_reparse_and_replay_through_patches() {
    for seed in 1..=12 {
        run_random_changes(seed * 0x9e37_79b9, lim(), 120);
    }
}

#[test]
fn random_changes_match_under_tight_limits() {
    let tight = Limits {
        max_nodes: 9,
        max_depth: 2,
        max_source: 90,
        max_text: 7,
        ..lim()
    };
    for seed in 1..=12 {
        run_random_changes(seed * 0x51ed_270b, tight, 120);
    }
}
