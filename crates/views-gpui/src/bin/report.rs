// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Timings for `cargo xtask report`: parse, evaluate and build a view of about 500 nodes and
//! one at the 2,000-node limit, the frame rate while their state changes, the cost of
//! streaming each one in, and the path a host runs: `ViewPane::append` a chunk at a time with
//! a frame after each, and the frames of a drag of the slider every card follows.
//!
//! Exits non-zero when a view does not draw, has an error, or streams in to a different
//! view than the one parsed at once. The timing targets are printed, not enforced: a shared
//! machine's timings vary too much to fail on.

use std::{process::ExitCode, rc::Rc, time::Instant};

use views_ir::{Artifact, Doc, Limits};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime};

/// A slider and a grid of `cards` cards, each with a heading, a computed line, a badge and a
/// progress bar, all bound to the slider's shared state: 9 nodes per card plus 3.
fn grid_view(cards: usize) -> String {
    let mut s = String::from(
        "<View version=\"0.1\" shared={{ n: 7 }}>\n  <Slider label=\"N\" bind={shared.n} min={0} max={100} />\n  <Grid cols={4} class=\"gap-3\">\n",
    );
    for i in 0..cards {
        s.push_str(&format!(
            "    <Card title=\"Card {i}\">\n      <Text>Value {{shared.n * {i}}} of {{currency(shared.n * {i} * 12)}}</Text>\n      <Badge tone=\"info\">#{i}</Badge>\n      <Progress value={{(shared.n * {i}) % 100}} />\n    </Card>\n"
        ));
    }
    s.push_str("  </Grid>\n</View>\n");
    s
}

fn us(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e6
}

/// Bytes per streamed chunk, about what a model emits per token batch.
const CHUNK: usize = 24;
/// Values the slider is dragged through.
const DRAG_STEPS: usize = 30;
/// Per streamed node and worst single chunk, in microseconds.
const PER_NODE_TARGET: f64 = 300.0;
const WORST_CHUNK_TARGET: f64 = 1000.0;
/// Frames drawn while state changes, for the frame rate.
const FRAMES: usize = 30;

struct Stream {
    chunks: usize,
    patches: usize,
    total_us: f64,
    worst_us: f64,
    /// Appends that fell back to a full re-parse.
    fallbacks: u64,
    /// The streamed view once the whole source is in.
    doc: Doc,
}

/// Feed the source `CHUNK` bytes at a time, as a model would.
fn stream(src: &str, lim: Limits) -> Stream {
    let mut art = Artifact::create("", lim);
    let t = Instant::now();
    let mut patches = 0;
    let mut worst = 0f64;
    for chunk in src.as_bytes().chunks(CHUNK) {
        let c = Instant::now();
        patches += art.append(std::str::from_utf8(chunk).expect("ascii")).len();
        worst = worst.max(us(c));
    }
    Stream {
        chunks: src.len().div_ceil(CHUNK),
        patches,
        total_us: us(t),
        worst_us: worst,
        fallbacks: art.fallbacks(),
        doc: art.doc().clone(),
    }
}

fn verdict(ok: bool) -> &'static str {
    if ok { "PASS" } else { "MISS" }
}

/// Print one section; `Err` says what failed.
fn section(cx: &mut ui::HeadlessAppContext, cards: usize, lim: Limits) -> Result<(), String> {
    let src = grid_view(cards);
    let errors: Vec<String> = views_catalog::check(&src)
        .diagnostics
        .into_iter()
        .filter(|d| d.severity == views_ir::Severity::Error)
        .map(|d| d.code)
        .collect();
    if !errors.is_empty() {
        return Err(format!("the view has errors: {errors:?}"));
    }
    let t = Instant::now();
    let doc = Doc::parse(&src, &lim);
    let parse_us = us(t);
    let nodes = doc.len();

    let t = Instant::now();
    let rt = Runtime::new(doc.clone(), Rc::new(DenyAll), MemoryStore::handle(), lim);
    let f = Frame::root();
    for id in doc.preorder() {
        let n = &doc.nodes[&id];
        for prop in n.bindings.keys().filter(|p| !p.starts_with("on")) {
            rt.eval(id, prop, &f);
        }
    }
    let eval_us = us(t);

    let first = views_gpui::headless::render(cx, &src, false, 1200.0, Rc::new(DenyAll))?;
    // A second pane in the same app, so renderer start-up is not counted.
    let shot = views_gpui::headless::render(cx, &src, false, 1200.0, Rc::new(DenyAll))?;
    if shot.image.width() == 0 || shot.image.height() == 0 {
        return Err("the view drew nothing".into());
    }
    // Frames while every card's numbers change: the frame rate a reader sees. Measured on
    // whatever renderer runs the report (a software one in CI), so it informs only.
    let mut times = views_gpui::headless::changing_frames(
        cx,
        &src,
        1200.0,
        Rc::new(DenyAll),
        FRAMES,
        &|rt, i| {
            let _ = rt.set(
                &["shared".into(), "n".into()],
                views_runtime::Value::Num(8.0 + i as f64),
            );
        },
    )?;
    times.sort_unstable();
    let median = times[times.len() / 2] as f64;
    let worst = times[times.len() - 1];
    let s = stream(&src, lim);
    if s.doc.root != doc.root || s.doc.nodes != doc.nodes {
        return Err(format!(
            "streamed in, the view differs from the one parsed at once ({} nodes, {nodes} parsed)",
            s.doc.len()
        ));
    }

    let host = views_gpui::headless::host_path(cx, &src, CHUNK, DRAG_STEPS, Rc::new(DenyAll))?;
    if host.source != src {
        return Err("streamed into a pane, the source differs from the one sent".into());
    }

    let budget = 1e6 / 60.0;
    // Parse, evaluate and build the elements, then lay out and paint them. The warm frame
    // re-runs build, layout and paint for the same tree.
    let total = parse_us + eval_us + shot.build_us.0 as f64 + shot.warm_frame_us as f64;
    let per_node = s.total_us / nodes as f64;
    println!("  view                {nodes} nodes, {} bytes", src.len());
    println!("  parse               {parse_us:>9.0} us");
    println!(
        "  evaluate            {eval_us:>9.0} us  ({} evaluations)",
        rt.evals()
    );
    println!(
        "  build elements      {:>9} us  (again, warm cache: {} us)",
        shot.build_us.0, shot.build_us.1
    );
    println!(
        "  layout and paint    {:>9} us  (warm frame, software renderer)",
        shot.warm_frame_us
    );
    println!(
        "  total               {total:>9.0} us  target {budget:.0} us (one frame at 60 Hz): {}",
        verdict(total <= budget)
    );
    println!(
        "  changing frames     {median:>9.0} us  median of {FRAMES}, worst {worst} us: {:.0} frames a second, target 60: {}",
        1e6 / median.max(1.0),
        verdict(median <= budget)
    );
    println!(
        "  first frame         {:>9} us  includes window creation and first glyph rasterization",
        shot.first_frame_us
    );
    println!(
        "  first app frame     {:>9} us  includes renderer start-up",
        first.first_frame_us
    );
    println!(
        "  streamed            {} chunks of {CHUNK} bytes, {} patches, {:.0} us total, {} fallbacks to a full re-parse",
        s.chunks, s.patches, s.total_us, s.fallbacks
    );
    println!(
        "  per streamed node   {per_node:>9.1} us  target {PER_NODE_TARGET:.0} us: {}",
        verdict(per_node < PER_NODE_TARGET)
    );
    println!(
        "  worst chunk         {:>9.1} us  target {WORST_CHUNK_TARGET:.0} us: {}",
        s.worst_us,
        verdict(s.worst_us < WORST_CHUNK_TARGET)
    );
    let (st, dr) = (host.stream, host.drag);
    println!(
        "  pane append+frame   {:>9} us  {} chunks, worst chunk {} us  target {budget:.0} us: {}",
        st.total_us,
        st.count,
        st.worst_us,
        verdict(st.worst_us as f64 <= budget)
    );
    println!(
        "  slider drag         {:>9} us  {} frames, worst frame {} us  target {budget:.0} us: {}",
        dr.total_us,
        dr.count,
        dr.worst_us,
        verdict(dr.count > 0 && dr.worst_us as f64 <= budget)
    );
    Ok(())
}

fn main() -> ExitCode {
    let lim = Limits::default();
    let mut cx = views_gpui::headless::context();
    println!("views report");
    let mut ok = true;
    for (name, cards) in [
        ("about 500 nodes", 71),
        ("at the node limit", (lim.max_nodes - 3) / 9),
    ] {
        println!("{name}");
        if let Err(e) = section(&mut cx, cards, lim) {
            eprintln!("  failed: {e}");
            ok = false;
        }
    }
    if cfg!(debug_assertions) {
        println!("(a debug build: the timings are not those of a release)");
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
