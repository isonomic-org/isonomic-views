// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Mixed changes in a fixed pseudo-random order: chunks streamed, text cut, inserted,
//! repeated and replaced, find-and-replace edits, lines swapped and the source cut back to a
//! prefix, under tight node and source limits. After each, the runtime that took the patches
//! agrees with one that took the whole map.

use std::rc::Rc;

use views_ir::{Artifact, Edit, Limits, Patch};
use views_runtime::{FixtureHost, Frame, Host, MemoryStore, Runtime, Value};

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
    Rc::new(FixtureHost::default().with_data("sales", Value::Num(3.0)))
}

/// Small deterministic generator, so the test needs no dependency and repeats exactly.
struct Rng(u64);

impl Rng {
    fn below(&mut self, m: usize) -> usize {
        self.0 = (self.0)
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % m.max(1)
    }
}

fn floor(s: &str, mut i: usize) -> usize {
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

fn ceil(s: &str, mut i: usize) -> usize {
    while !s.is_char_boundary(i) {
        i += 1;
    }
    i
}

const SNIPPETS: [&str; 14] = [
    "<Text>x {local.n}</Text>",
    "{",
    "}",
    "<",
    ">",
    "</",
    "\"",
    " onPress={{",
    "<Button onPress={local.n = }>",
    "<Stack>",
    "</Stack>",
    "key={",
    "{data.other}",
    "{data.sales}",
];

fn check(art: &Artifact, a: &mut Runtime, b: &mut Runtime, p: &[Patch], at: &str) {
    a.apply(art.doc(), p);
    b.set_doc(art.doc().clone());
    assert_eq!(a.doc(), art.doc(), "{at}: map");
    assert_eq!(a.diagnostics(), b.diagnostics(), "{at}: diagnostics");
    assert_eq!(a.local(), b.local(), "{at}: local");
    assert_eq!(a.shared(), b.shared(), "{at}: shared");
    let values = |rt: &Runtime| {
        let mut out = vec![];
        for n in rt.doc().nodes.values() {
            for prop in n.bindings.keys().filter(|p| !p.starts_with("on")) {
                out.push(rt.eval(n.id, prop, &Frame::root()));
            }
        }
        out
    };
    let (va, vb) = (values(a), values(b));
    assert_eq!(va, vb, "{at}: values");
    assert_eq!(
        a.diagnostics(),
        b.diagnostics(),
        "{at}: diagnostics after eval"
    );
    assert_eq!(a.evals(), b.evals(), "{at}: evaluations");
    assert_eq!(a.fallbacks(), 0, "{at}: the patches did not fit");
}

/// One change chosen by `rng` to the source `cur`, of which `pos` bytes have streamed in.
fn step(art: &mut Artifact, cur: &mut String, pos: &mut usize, rng: &mut Rng) -> Vec<Patch> {
    match rng.below(6) {
        0 | 1 => {
            if *pos >= cur.len() {
                return vec![];
            }
            let end = ceil(cur, (*pos + 1 + rng.below(40)).min(cur.len()));
            let chunk = cur[*pos..end].to_string();
            *pos = end;
            art.append(&chunk)
        }
        2 => {
            let mut s = cur.clone();
            let i = floor(&s, rng.below(s.len()));
            let j = ceil(&s, (i + rng.below(60)).min(s.len()));
            let snippet = SNIPPETS[rng.below(SNIPPETS.len())];
            match rng.below(4) {
                0 => s.replace_range(i..j, ""),
                1 => s.insert_str(i, snippet),
                2 => {
                    let d = s[i..j].to_string();
                    s.insert_str(j, &d);
                }
                _ => s.replace_range(i..j, snippet),
            }
            (*cur, *pos) = (s.clone(), s.len());
            art.replace_source(s)
        }
        3 => {
            let i = floor(cur, rng.below(cur.len()));
            let j = ceil(cur, (i + 3 + rng.below(12)).min(cur.len()));
            let find = cur[i..j].to_string();
            let with = format!("{find}{}", SNIPPETS[rng.below(SNIPPETS.len())]);
            match art.apply_edits(&[Edit::new(find, with)]) {
                Ok(p) => {
                    *cur = art.source().to_string();
                    *pos = cur.len();
                    p
                }
                Err(_) => vec![],
            }
        }
        4 => {
            let mut lines: Vec<&str> = cur.lines().collect();
            if lines.len() <= 2 {
                return vec![];
            }
            let (i, j) = (rng.below(lines.len()), rng.below(lines.len()));
            lines.swap(i, j);
            let s = lines.join("\n");
            (*cur, *pos) = (s.clone(), s.len());
            art.replace_source(s)
        }
        _ => {
            let k = floor(cur, rng.below(cur.len()));
            *pos = k;
            art.replace_source(cur[..k].to_string())
        }
    }
}

/// Given every corpus view and four fixed seeds, when 60 mixed changes are made to each,
/// then after every change both runtimes agree on map, diagnostics, state, values and the
/// number of evaluations, and the patches always fit.
#[test]
fn mixed_changes_by_patches_match_taking_the_whole_map() {
    let lim = Limits {
        max_nodes: 40,
        max_source: 900,
        ..Limits::default()
    };
    for (name, src) in corpus() {
        for seed in 0..4u64 {
            let mut rng = Rng(seed * 7919 + name.len() as u64);
            let mut art = Artifact::create("", lim);
            let rt = |art: &Artifact| {
                Runtime::new(art.doc().clone(), host(), MemoryStore::handle(), lim)
            };
            let (mut a, mut b) = (rt(&art), rt(&art));
            let (mut cur, mut pos) = (src.clone(), 0);
            for i in 0..60 {
                let p = step(&mut art, &mut cur, &mut pos, &mut rng);
                check(
                    &art,
                    &mut a,
                    &mut b,
                    &p,
                    &format!("{name} seed {seed} step {i}"),
                );
            }
        }
    }
}
