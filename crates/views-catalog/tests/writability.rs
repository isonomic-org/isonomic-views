// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The writability check: every brief in `qa/writability` passes for this catalog version,
//! the committed score table is current (`cargo xtask writability` writes it), and every
//! component has a brief, apart from those listed as not covered yet, so a new component
//! ships only with a brief that passes.

use std::{fs, path::PathBuf};

use views_catalog::{Brief, COMPONENTS, Summary, TABLE_HEADER, VERSION, score, table_row};

fn dir() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../qa/writability"))
}

fn sorted_files(p: PathBuf) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = (fs::read_dir(p).into_iter().flatten().flatten())
        .map(|e| e.path())
        .collect();
    v.sort();
    v
}

fn briefs() -> Vec<Brief> {
    sorted_files(dir().join("briefs"))
        .iter()
        .map(|p| {
            let name = p.file_stem().unwrap().to_string_lossy();
            Brief::parse(&name, &fs::read_to_string(p).unwrap())
        })
        .collect()
}

fn summary(b: &Brief) -> Summary {
    let answers = sorted_files(dir().join("answers").join(VERSION).join(&b.name));
    let scores: Vec<_> = (answers.iter())
        .map(|p| score(b, &fs::read_to_string(p).unwrap()))
        .collect();
    Summary::of(&scores)
}

#[test]
fn every_brief_passes() {
    let all = briefs();
    assert!(all.len() >= 8);
    for b in &all {
        let s = summary(b);
        assert!(s.passes(), "{}: {s:?}", b.name);
    }
}

#[test]
fn the_score_table_is_current() {
    let table = fs::read_to_string(dir().join("scores.tsv")).unwrap();
    let mut lines = table.lines();
    assert_eq!(lines.next(), Some(TABLE_HEADER));
    let ours: Vec<&str> = lines
        .filter(|l| l.starts_with(&format!("{VERSION}\t")))
        .collect();
    let want: Vec<String> = briefs()
        .iter()
        .map(|b| table_row(VERSION, &b.name, &summary(b)))
        .collect();
    assert_eq!(ours, want, "run cargo xtask writability");
}

#[test]
fn every_component_has_a_brief_or_is_listed_as_not_covered_yet() {
    let needed: Vec<String> = briefs().into_iter().flat_map(|b| b.needs).collect();
    let listed = fs::read_to_string(dir().join("uncovered.txt")).unwrap();
    let listed: Vec<&str> = (listed.lines())
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    for c in COMPONENTS {
        let has = needed.iter().any(|n| n == c.tag);
        let excused = listed.contains(&c.tag);
        assert!(
            has || excused,
            "<{}> needs a brief in qa/writability/briefs",
            c.tag
        );
        assert!(
            !(has && excused),
            "<{}> has a brief: take it off uncovered.txt",
            c.tag
        );
    }
}

#[test]
fn prose_around_a_view_and_a_repairable_mistake_are_scored_apart() {
    let b = Brief::parse("x", "needs: Text\n---\nSay hi.");
    let s = score(
        &b,
        "Sure:\n```view\n<View version=\"0.1\"><Text>Hi</Text></View>\n```\nDone.",
    );
    assert!(s.found && s.valid && s.passed(), "{s:?}");
    let s = score(
        &b,
        "<View version=\"0.1\"><VStack><Text>Hi</Text></VStack></View>",
    );
    assert!(!s.valid && s.repaired && !s.passed(), "{s:?}");
    let s = score(&b, "No view here.");
    assert!(!s.found && !s.passed());
}

#[test]
fn accessibility_expectations_are_checked() {
    let b = Brief::parse("x", "needs: Image\na11y: yes\n---\nA photo.");
    let s = score(
        &b,
        "<View version=\"0.1\"><Image asset=\"a\" alt=\"\" /></View>",
    );
    assert!(!s.accessible, "{s:?}");
    let s = score(
        &b,
        "<View version=\"0.1\"><Image asset=\"a\" alt=\"A lake\" /></View>",
    );
    assert!(s.accessible, "{s:?}");
}
