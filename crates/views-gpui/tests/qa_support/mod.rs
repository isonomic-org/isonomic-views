// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Helpers shared by the stress and keyboard tests: the corpus, a pane with the fixture
//! host, what every node shows, and a `main` that keeps cases for open issues aside.
//! Every pane opened here runs on a stopped frame clock, so no frame is cut by real time.

#![allow(dead_code)]

use views_gpui::{FrameClock, ViewPane};
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, MemoryStore};

use crate::layout_support::{self, Shown};

pub fn corpus() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus");
    let mut out: Vec<(String, String)> = std::fs::read_dir(dir)
        .expect("corpus")
        .filter_map(|e| {
            let p = e.ok()?.path();
            (p.extension()? == "view").then(|| {
                let name = p.file_stem().unwrap().to_string_lossy().to_string();
                (name, std::fs::read_to_string(&p).unwrap())
            })
        })
        .collect();
    out.sort();
    out
}

/// A frame clock that never moves: the frame budget never runs out.
struct Stopped;

impl FrameClock for Stopped {
    fn start(&mut self) {}

    fn elapsed_us(&self) -> u64 {
        0
    }
}

fn stopped(mut pane: ViewPane) -> ViewPane {
    pane.set_clock(Box::new(Stopped));
    pane
}

/// A pane with no host, like `Shown::open`, on a stopped clock.
pub fn open(src: &str, w: f32, h: f32) -> Shown {
    let src = src.to_string();
    Shown::with(move || stopped(ViewPane::new(&src)), w, h)
}

pub fn with_fixtures(src: &str, w: f32, h: f32) -> Shown {
    let src = src.to_string();
    Shown::with(
        move || {
            stopped(ViewPane::with_host(
                &src,
                std::rc::Rc::new(FixtureHost::default()),
                MemoryStore::handle(),
                Limits::default(),
            ))
        },
        w,
        h,
    )
}

/// What every node shows, in document order.
pub fn shown_all(s: &mut Shown) -> Vec<(NodeId, String)> {
    let pane = s.pane.clone();
    s.cx.update(|cx| {
        let p = pane.read(cx);
        p.runtime()
            .doc()
            .preorder()
            .into_iter()
            .filter_map(|id| p.shown(id).map(|t| (id, t.to_string())))
            .collect()
    })
}

pub type Case = (&'static str, fn());

/// Run `cases`, or with `--ignored` the cases that show an open issue, each with its link.
pub fn run(file: &str, cases: &[Case], ignored: &[(&'static str, &'static str, fn())]) {
    if std::env::args().any(|a| a == "--ignored") {
        let cases: Vec<Case> = ignored.iter().map(|(n, _, f)| (*n, *f)).collect();
        layout_support::run(&format!("{file} (ignored)"), &cases);
    } else {
        for (name, issue, _) in ignored {
            println!("case {name} ... ignored, {issue}");
        }
        layout_support::run(file, cases);
    }
}
