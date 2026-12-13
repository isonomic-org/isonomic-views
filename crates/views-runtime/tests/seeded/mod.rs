// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Seeded random-sequence rules: a small generator, and a runner that runs a rule once per
//! seed and names the seed of a failure so that it can be replayed.
//!
//! - `VIEWS_SEED=<n>` runs only seed `n` (decimal or `0x` hex) of every rule in the file.
//! - `VIEWS_ITERATIONS=<n>` runs `n` seeds per rule instead of the rule's default.
//! - `VIEWS_SEED_BASE=<n>` starts from another base, so a nightly run can try new seeds.
//!
//! The seeds of failures found once are kept in each rule's regression list and run first.

#![allow(dead_code)]

use std::panic::{self, AssertUnwindSafe};

/// A small generator (SplitMix64): no dependency, and the same seed gives the same run.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n` (0 when `n` is 0).
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next() % n as u64) as usize
        }
    }

    /// A number in `lo..=hi`.
    pub fn range(&mut self, lo: usize, hi: usize) -> usize {
        lo + self.below(hi - lo + 1)
    }

    /// True one time in `n`.
    pub fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    /// Shuffle in place (Fisher-Yates).
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}

fn env_number(name: &str) -> Option<u64> {
    let v = std::env::var(name).ok()?;
    let v = v.trim();
    match v.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => v.parse().ok(),
    }
    .or_else(|| panic!("{name}={v:?} is not a number"))
}

/// The seed of run `i` of `rule`: different for every rule, the same on every machine.
fn seed_of(rule: &str, base: u64, i: u64) -> u64 {
    let name = rule.bytes().fold(0xCBF2_9CE4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3)
    });
    // Each base starts somewhere unrelated, so two bases share no run of seeds.
    let start = Rng::new(name ^ base.wrapping_mul(0x9E37_79B9_7F4A_7C15)).next();
    Rng::new(start.wrapping_add(i)).next()
}

/// Run `case` once per seed: first the `regressions`, then `default` seeds (or as many as
/// `VIEWS_ITERATIONS` says). A failure is reported with its seed and how to replay it, then
/// fails the test as it would have.
pub fn rule(file: &str, rule: &str, regressions: &[u64], default: u64, case: impl Fn(&mut Rng)) {
    let seeds: Vec<u64> = match env_number("VIEWS_SEED") {
        Some(seed) => vec![seed],
        None => {
            let n = env_number("VIEWS_ITERATIONS").unwrap_or(default);
            let base = env_number("VIEWS_SEED_BASE").unwrap_or(0);
            let fresh = (0..n).map(|i| seed_of(rule, base, i));
            regressions.iter().copied().chain(fresh).collect()
        }
    };
    for seed in seeds {
        let mut rng = Rng::new(seed);
        if let Err(e) = panic::catch_unwind(AssertUnwindSafe(|| case(&mut rng))) {
            eprintln!(
                "\nrule {rule} failed at seed {seed:#x}; replay it with\n  \
                 VIEWS_SEED={seed:#x} cargo test -p views-runtime --test {file} {rule}\n"
            );
            panic::resume_unwind(e);
        }
    }
}

/// The corpus views, by file name, in name order.
pub fn corpus() -> Vec<(String, String)> {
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

/// The nearest character boundary at or before `i`.
pub fn floor(s: &str, mut i: usize) -> usize {
    i = i.min(s.len());
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// Cut `src` into chunks of random sizes: mostly short, sometimes one byte, sometimes long.
pub fn chunks<'a>(src: &'a str, rng: &mut Rng) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < src.len() {
        let n = match rng.below(8) {
            0 => 1,
            1 => rng.range(64, 400),
            _ => rng.range(1, 24),
        };
        let mut end = (at + n).min(src.len());
        while !src.is_char_boundary(end) {
            end += 1;
        }
        out.push(&src[at..end]);
        at = end;
    }
    out
}

/// Pieces a random change puts into a view: well formed and broken.
pub const SNIPPETS: &[&str] = &[
    "<Text>x {local.n}</Text>",
    "<Badge tone=\"info\">new</Badge>",
    "<Row><Button>A</Button></Row>",
    "{",
    "}",
    "<",
    ">",
    "</",
    "\"",
    "/>",
    "key={",
    "{data.other}",
    "<Col>",
    "</Col>",
    "é",
    "{local.n + 1}",
    "<!-- c -->",
];

/// One random change to `src`: a cut, an insert, a copy of a span, or a replacement.
pub fn mutate(src: &str, rng: &mut Rng) -> String {
    let mut s = src.to_string();
    if s.is_empty() {
        return rng.pick(SNIPPETS).to_string();
    }
    let i = floor(&s, rng.below(s.len()));
    let mut j = (i + rng.below(60)).min(s.len());
    while !s.is_char_boundary(j) {
        j += 1;
    }
    let snippet = *rng.pick(SNIPPETS);
    match rng.below(4) {
        0 => s.replace_range(i..j, ""),
        1 => s.insert_str(i, snippet),
        2 => {
            let d = s[i..j].to_string();
            s.insert_str(j, &d);
        }
        _ => s.replace_range(i..j, snippet),
    }
    s
}
