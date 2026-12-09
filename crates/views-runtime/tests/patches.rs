// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A change taken as patches (`Runtime::apply`) leaves the runtime as taking the whole new
//! map (`Runtime::set_doc`) does, and costs in proportion to the patches, not to the view.

use std::rc::Rc;

use views_ir::{Artifact, Doc, Limits, Patch};
use views_runtime::{DenyAll, FixtureHost, Frame, Host, MemoryStore, Runtime, Value};

fn corpus() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus");
    let mut out: Vec<(String, String)> = std::fs::read_dir(dir)
        .expect("corpus directory")
        .filter_map(|e| {
            let p = e.ok()?.path();
            if p.extension()? != "view" {
                return None;
            }
            let name = p.file_name()?.to_string_lossy().into_owned();
            Some((name, std::fs::read_to_string(&p).ok()?))
        })
        .collect();
    out.sort();
    out
}

fn host() -> Rc<dyn Host> {
    // One name answers and the rest are denied, so both answers and denials are compared.
    Rc::new(FixtureHost::default().with_data("sales", Value::Num(3.0)))
}

/// A runtime that takes patches and one that takes the whole map, over the same start.
struct Pair {
    art: Artifact,
    by_patch: Runtime,
    whole: Runtime,
}

impl Pair {
    fn new(src: &str, lim: Limits) -> Pair {
        let art = Artifact::create(src, lim);
        let rt = |h: Rc<dyn Host>| Runtime::new(art.doc().clone(), h, MemoryStore::handle(), lim);
        let (by_patch, whole) = (rt(host()), rt(host()));
        Pair {
            art,
            by_patch,
            whole,
        }
    }

    fn take(&mut self, patches: &[Patch]) {
        self.by_patch.apply(self.art.doc(), patches);
        self.whole.set_doc(self.art.doc().clone());
    }

    /// Evaluate every binding but action lists at the root, in both, in the same order.
    fn eval_all(&self) -> Vec<Value> {
        let mut out = vec![];
        for rt in [&self.by_patch, &self.whole] {
            for n in rt.doc().nodes.values() {
                for prop in n.bindings.keys().filter(|p| !p.starts_with("on")) {
                    out.push(rt.eval(n.id, prop, &Frame::root()));
                }
            }
        }
        out
    }

    fn check(&self, at: &str, deep: bool) {
        let (a, b) = (&self.by_patch, &self.whole);
        assert_eq!(a.doc(), self.art.doc(), "{at}: map");
        assert_eq!(a.doc(), b.doc(), "{at}: map");
        assert_eq!(a.diagnostics(), b.diagnostics(), "{at}: diagnostics");
        assert_eq!(a.local(), b.local(), "{at}: local");
        assert_eq!(a.shared(), b.shared(), "{at}: shared");
        assert_eq!(a.state("data"), b.state("data"), "{at}: data");
        if deep {
            let v = self.eval_all();
            let (x, y) = v.split_at(v.len() / 2);
            assert_eq!(x, y, "{at}: values");
            assert_eq!(
                a.diagnostics(),
                b.diagnostics(),
                "{at}: diagnostics after eval"
            );
        }
        assert_eq!(a.evals(), b.evals(), "{at}: evaluations");
        assert_eq!(a.fallbacks(), 0, "{at}: the patches did not fit");
    }
}

/// Given every corpus view, when it streams in one character at a time, then after every
/// chunk the runtime that took the patches holds the map, diagnostics, state and values of
/// the one that took the whole map, and it evaluated exactly as often.
#[test]
fn streaming_every_prefix_by_patches_matches_taking_the_whole_map() {
    let lim = Limits::default();
    for (name, src) in corpus() {
        let mut pair = Pair::new("", lim);
        let mut at = 0;
        for (i, ch) in src.char_indices() {
            let p = pair.art.append(&src[i..i + ch.len_utf8()]);
            pair.take(&p);
            at += 1;
            pair.check(&format!("{name} at char {at}"), at % 16 == 0);
        }
        pair.check(&format!("{name} whole"), true);
    }
}

/// Given every corpus view, when each line in turn is removed, swapped with the next one
/// and put back (removes, inserts and moves), and one unique line is edited, then the two
/// runtimes agree after every change.
#[test]
fn edits_by_patches_match_taking_the_whole_map() {
    let lim = Limits::default();
    for (name, src) in corpus() {
        let lines: Vec<&str> = src.lines().collect();
        let mut pair = Pair::new(&src, lim);
        pair.check(&format!("{name} start"), true);
        for i in 0..lines.len().saturating_sub(1) {
            let mut without = lines.clone();
            without.remove(i);
            let mut swapped = lines.clone();
            swapped.swap(i, i + 1);
            for (what, text) in [
                ("without", without.join("\n")),
                ("swapped", swapped.join("\n")),
                ("back", src.clone()),
            ] {
                let p = pair.art.replace_source(text);
                pair.take(&p);
                pair.check(&format!("{name} line {i} {what}"), true);
            }
        }
        if let Some(line) = lines
            .iter()
            .find(|l| l.trim().len() > 3 && src.matches(*l).count() == 1)
        {
            let edit = views_ir::Edit::new(*line, format!("{line}\n<Text>x {{local.n}}</Text>"));
            let p = pair.art.apply_edits(&[edit]).expect("a unique line");
            pair.take(&p);
            pair.check(&format!("{name} edited"), true);
        }
    }
}

/// Given a view whose start reads data and whose state was written, when the root's start
/// gains a field by patches, then the new field is merged and the written value kept, as
/// with the whole map.
#[test]
fn a_new_starting_field_by_patches_is_merged_as_with_the_whole_map() {
    let lim = Limits::default();
    let src = r#"<View local={{ n: 1 }}><Text>{local.n} {data.sales}</Text></View>"#;
    let mut pair = Pair::new(src, lim);
    for rt in [&pair.by_patch, &pair.whole] {
        rt.set_state("local.n", Value::Num(5.0)).unwrap();
    }
    let p = pair
        .art
        .apply_edits(&[views_ir::Edit::new("n: 1", "n: 1, m: data.sales")])
        .unwrap();
    pair.take(&p);
    pair.check("edited", true);
    assert_eq!(pair.by_patch.state("local.n"), Value::Num(5.0));
    assert_eq!(pair.by_patch.state("local.m"), Value::Num(3.0));
}

const ROWS: usize = 700;

fn rows(n: usize) -> String {
    let mut s = String::from("<View local={{ n: 1 }}><Stack>");
    for i in 0..n {
        s.push_str(&format!("<Text>Row {i} {{local.n}}</Text>"));
    }
    s
}

/// Given a view of over 2,000 nodes that is still streaming, with every value evaluated,
/// when one more row streams in, then taking its patches looks at a few nodes and table
/// entries per patch, while taking the whole map looks at every node.
#[test]
fn a_chunk_by_patches_touches_its_patches_not_the_view() {
    let lim = Limits {
        max_nodes: 10_000,
        ..Limits::default()
    };
    let mut pair = Pair::new(&rows(ROWS), lim);
    assert!(pair.art.doc().len() > 2_000, "{}", pair.art.doc().len());
    pair.eval_all();
    let p = pair.art.append("<Text>Row new {local.n}</Text>");
    assert!(!p.is_empty() && p.len() < 10, "{p:?}");
    let (a, b) = (pair.by_patch.doc_work(), pair.whole.doc_work());
    pair.take(&p);
    let by_patch = pair.by_patch.doc_work() - a;
    let whole = pair.whole.doc_work() - b;
    assert!(by_patch <= 4 * p.len() as u64 + 8, "{by_patch} for {p:?}");
    assert!(whole > 2_000, "{whole}");
    pair.check("new row", true);
}

/// Given the same large view, when an edit removes one row, then taking its patches looks
/// at that row's nodes and entries, not at the view.
#[test]
fn a_removed_row_by_patches_touches_only_that_row() {
    let lim = Limits {
        max_nodes: 10_000,
        ..Limits::default()
    };
    let src = rows(ROWS) + "</Stack></View>";
    let mut pair = Pair::new(&src, lim);
    pair.eval_all();
    let p = pair
        .art
        .apply_edits(&[views_ir::Edit::new("<Text>Row 350 {local.n}</Text>", "")])
        .unwrap();
    let (a, b) = (pair.by_patch.doc_work(), pair.whole.doc_work());
    pair.take(&p);
    let by_patch = pair.by_patch.doc_work() - a;
    let whole = pair.whole.doc_work() - b;
    // A row is three nodes; each brings its cached value and parsed formula.
    assert!(by_patch <= 4 * p.len() as u64 + 20, "{by_patch} for {p:?}");
    assert!(whole > 2_000, "{whole}");
    pair.check("removed row", true);
}

/// Given patches that do not lead to the map handed over, when they are applied, then the
/// runtime notices the maps differ and takes the whole map.
#[test]
fn patches_that_do_not_fit_fall_back_to_the_whole_map() {
    let lim = Limits::default();
    let mut rt = Runtime::new(
        Doc::parse("<View><Text>a</Text></View>", &lim),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        lim,
    );
    let (next, _) = rt
        .doc()
        .reparse("<View><Text>a</Text><Text>b</Text></View>", &lim);
    rt.apply(&next, &[]);
    assert_eq!(rt.doc(), &next);
    assert_eq!(rt.fallbacks(), 1);
}
