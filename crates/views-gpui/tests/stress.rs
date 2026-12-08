// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless stress tests for the renderer: every corpus view streamed in small
//! chunks with a frame after each, rapid replacement of the source, many windows at once,
//! typed text across streaming and edits, a session of resizes and clicks, rows that come
//! and go, hostile sources, and crossed bounds on a slider and a number input.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.
//! Cases that show an open issue run only with `--ignored`; each names its issue.

mod layout_support;
mod qa_support;

use layout_support::{Gen, Shown};
use qa_support::{Case, corpus, shown_all, with_fixtures};
use ui::{component::input::InputEvent, test::TestWindowExt};
use views_expr::Value;

fn draw(s: &mut Shown) {
    s.cx.update_window(s.h, |_, window, cx| window.render_frame(cx))
        .expect("frame");
}

/// Views that stream to a different result because of an open issue
/// (https://github.com/isonomic-org/isonomic-views/issues/125); the ignored case
/// `the_views_with_an_open_accordion_stream_like_the_whole` streams them.
const STREAM_KNOWN: &[&str] = &["faq", "photosynthesis-explainer", "release-notes"];

fn every_corpus_view_streams_in_small_chunks_with_a_frame_after_each() {
    stream_corpus(|name| !STREAM_KNOWN.contains(&name));
}

/// The views left out above, streamed the same way: fails until the issue is fixed.
fn the_views_with_an_open_accordion_stream_like_the_whole() {
    stream_corpus(|name| STREAM_KNOWN.contains(&name));
}

/// Stream each corpus view `pick` accepts in small chunks, a frame after each, and compare
/// the result with the view given whole.
fn stream_corpus(pick: impl Fn(&str) -> bool) {
    let mut g = Gen::new(7);
    let mut ran = 0;
    for (name, src) in corpus() {
        if !pick(&name) {
            continue;
        }
        ran += 1;
        let mut s = with_fixtures("", 720., 900.);
        let mut i = 0;
        while i < src.len() {
            let mut j = (i + 1 + g.below(9) as usize).min(src.len());
            while !src.is_char_boundary(j) {
                j += 1;
            }
            let chunk = src[i..j].to_string();
            let pane = s.pane.clone();
            s.cx.update(|cx| pane.update(cx, |p, cx| drop(p.append(&chunk, cx))));
            draw(&mut s);
            i = j;
        }
        s.frames();
        let streamed = shown_all(&mut s);
        let mut whole = with_fixtures(&src, 720., 900.);
        assert_eq!(
            streamed,
            shown_all(&mut whole),
            "{name}: streamed differs from whole"
        );
        eprintln!("{name}: {} bytes streamed", src.len());
    }
    assert!(ran > 0, "no corpus view picked");
}

fn replacing_the_source_rapidly_keeps_state_bounded() {
    let views = corpus();
    let mut s = with_fixtures(&views[0].1, 720., 900.);
    let mut counts = Vec::new();
    for round in 0..3 {
        for (_, src) in &views {
            let pane = s.pane.clone();
            let src = src.clone();
            s.cx.update(|cx| pane.update(cx, |p, cx| drop(p.set_source(&src, cx))));
            draw(&mut s);
        }
        s.frames();
        let pane = s.pane.clone();
        counts.push(s.cx.update(|cx| pane.read(cx).state_count()));
        eprintln!("round {round}: held {:?}", counts.last());
    }
    assert!(
        counts[2] <= counts[0] + 5,
        "held state grows across rounds: {counts:?}"
    );
}

fn forty_windows_open_at_once() {
    let views = corpus();
    let mut open = Vec::new();
    for (_, src) in views.iter().cycle().take(40) {
        open.push(with_fixtures(src, 480., 640.));
    }
    for s in &mut open {
        s.frames();
    }
    for s in &mut open {
        let pane = s.pane.clone();
        let frames = s.cx.update(|cx| pane.read(cx).frames());
        assert!(frames > 0, "a window drew no frame");
    }
}

const TYPED: &str = r#"<View version="0.1" local={{ note: "" }}>
  <Col class="gap-2">
    <TextField bind={local.note} label="Note" />
    <Text>Typed: {local.note}</Text>
"#;

fn typed_text_survives_streaming_and_edits() {
    let mut s = qa_support::open(TYPED, 720., 600.);
    let field = s.node("TextField", 0);
    let pane = s.pane.clone();
    s.window(move |window, cx| {
        let input = pane.read(cx).input(field).expect("input");
        input.update(cx, |st, cx| {
            st.focus(window, cx);
            st.set_value("hello", window, cx);
            cx.emit(InputEvent::Change);
        });
    });
    assert_eq!(s.get(&["local", "note"]), Value::str("hello"));
    for chunk in ["    <Text>more", "</Text>\n", "  </Col>\n", "</View>\n"] {
        s.append(chunk);
    }
    s.edit("label=\"Note\"", "label=\"Your note\"");
    assert_eq!(s.node("TextField", 0), field, "the field keeps its ID");
    let pane = s.pane.clone();
    let held = s.cx.update(|cx| {
        let p = pane.read(cx);
        p.input(field).map(|i| i.read(cx).value().to_string())
    });
    assert_eq!(held.as_deref(), Some("hello"));
    assert_eq!(s.get(&["local", "note"]), Value::str("hello"));
}

const COUNTER: &str = r#"<View version="0.1" local={{ n: 0 }}>
  <Col class="gap-2 sm:gap-4 md:p-4 lg:p-8">
    <Grid cols={{ base: 1, md: 2, lg: 4 }}><Text>A</Text><Text>B</Text><Text>C</Text></Grid>
    <Text>Count {local.n}</Text>
    <Button onClick={set(local.n, local.n + 1)}>Add</Button>
  </Col>
</View>"#;

fn a_long_session_of_clicks_and_resizes_stays_flat() {
    let mut s = qa_support::open(COUNTER, 720., 600.);
    let button = s.eid("Button", 0);
    let widths = [320., 500., 800., 1100., 700., 470.];
    let pane = s.pane.clone();
    let evals = |s: &mut Shown| s.cx.update(|cx| pane.read(cx).runtime().evals());
    let held = |s: &mut Shown| s.cx.update(|cx| pane.read(cx).state_count());
    // Cost is counted, never timed: evaluations per click and component state held.
    let mut costs = Vec::new();
    let mut holds = Vec::new();
    for round in 0..300 {
        let before = evals(&mut s);
        s.click(button.clone());
        let cost = evals(&mut s) - before;
        if round % 10 == 0 {
            let w = widths[(round / 10) % widths.len()];
            s.resize(w, 600.);
        }
        if round % 50 == 49 {
            costs.push(cost);
            holds.push(held(&mut s));
        }
    }
    eprintln!("evals per click, every 50 rounds: {costs:?}; held: {holds:?}");
    assert_eq!(s.get(&["local", "n"]), Value::Num(300.0));
    assert!(costs[0] > 0);
    assert!(
        costs.iter().all(|c| *c == costs[0]),
        "a click grows in cost: {costs:?}"
    );
    assert!(
        holds.iter().all(|h| *h == holds[0]),
        "held state grows: {holds:?}"
    );
}

const ROWS: &str = r#"<View version="0.1" local={{ rows: [], next: 0 }}>
  <Button onClick={append(local.rows, { id: local.next, text: "" }); set(local.next, local.next + 1)}>Add</Button>
  <Button onClick={remove(local.rows, 0)}>Drop</Button>
  <For each={local.rows} as="r" key={r.id}>
    <Row><TextField bind={r.text} placeholder="Row" /><Checkbox bind={r.done} label="Done" /></Row>
  </For>
</View>"#;

fn rows_that_come_and_go_release_their_component_state() {
    let mut s = qa_support::open(ROWS, 720., 900.);
    let add = s.eid("Button", 0);
    let drop = s.eid("Button", 1);
    let pane = s.pane.clone();
    let mut held = Vec::new();
    for round in 0..200 {
        s.click(add.clone());
        s.click(add.clone());
        s.click(drop.clone());
        s.click(drop.clone());
        if round % 50 == 0 {
            s.click(add.clone());
        }
        if round % 40 == 39 {
            held.push(s.cx.update(|cx| pane.read(cx).state_count()));
        }
    }
    let rows = s
        .get(&["local", "rows"])
        .as_list()
        .map_or(0, <[Value]>::len);
    eprintln!("rows {rows}, held state every 40 rounds: {held:?}");
    assert!(
        *held.last().unwrap() <= rows * 4 + 8,
        "held state for gone rows: {held:?}"
    );
}

fn hostile_sources_render_without_panicking() {
    let deep = format!(
        "<View version=\"0.1\">{}<Text>x</Text>",
        "<Col>".repeat(500)
    );
    let wide = format!(
        "<View version=\"0.1\"><Row>{}</Row></View>",
        "<Badge>b</Badge>".repeat(2_500)
    );
    let long = format!(
        "<View version=\"0.1\"><Text>{}</Text></View>",
        "word ".repeat(4_000)
    );
    let unicode = "<View version=\"0.1\"><Text>\u{202e}abc \u{200b}\u{fe0f}🙂‍↔️ é\u{301} 日本語 \u{0}</Text><Heading>\t\r\n</Heading></View>";
    let attrs = "<View version=\"0.1\"><Text class=\"p-999 gap-x text-[#f00] w-[13px] sm:md:lg:p-2\" tone=\"rainbow\">c</Text><Button variant=\"x\" size=\"9\" onClick={nope()}>b</Button><Image asset=\"\" ratio=\"0/0\" /><Grid cols=\"-1\"><Text>g</Text></Grid><Chart type=\"pie\" data={[{a: 0/0}]} /><Progress value={1e9} /><ProgressRing value={-5} /><Slider min={0} max={0} bind={local.x} /><NumberInput min={0} max={0} bind={local.x} /></View>";
    for src in [
        deep.as_str(),
        wide.as_str(),
        long.as_str(),
        unicode,
        attrs,
        "",
        " ",
        "<",
        "<View",
        "</View>",
        "{",
        "<View version=\"0.1\">{",
    ] {
        let mut s = with_fixtures(src, 360., 400.);
        s.resize(1200., 400.);
        let _ = shown_all(&mut s);
    }
}

/// A slider whose bounds are the wrong way round, or not numbers, is drawn, not a panic.
fn a_slider_with_its_bounds_reversed_does_not_panic() {
    for (lo, hi) in [("10", "1"), ("num(\"NaN\")", "5"), ("0", "num(\"NaN\")")] {
        let src = format!(
            "<View version=\"0.1\" local={{{{ x: 3 }}}}><Slider bind={{local.x}} min={{{lo}}} max={{{hi}}} /></View>"
        );
        let mut s = qa_support::open(&src, 720., 400.);
        s.frames();
    }
}

/// A number typed into a field whose bounds are the wrong way round is stored, not a panic.
fn a_number_input_with_its_bounds_reversed_does_not_panic() {
    let src = "<View version=\"0.1\" local={{ x: 3 }}><NumberInput bind={local.x} min={10} max={1} /></View>";
    let mut s = qa_support::open(src, 720., 400.);
    let id = s.node("NumberInput", 0);
    let pane = s.pane.clone();
    s.window(move |window, cx| {
        let input = pane.read(cx).input(id).expect("input");
        input.update(cx, |st, cx| {
            st.focus(window, cx);
            st.set_value("5", window, cx);
            cx.emit(InputEvent::Change);
        });
    });
    s.press("enter");
    let _ = s.get(&["local", "x"]);
}

const CASES: &[Case] = &[
    (
        "every_corpus_view_streams_in_small_chunks_with_a_frame_after_each",
        every_corpus_view_streams_in_small_chunks_with_a_frame_after_each,
    ),
    (
        "replacing_the_source_rapidly_keeps_state_bounded",
        replacing_the_source_rapidly_keeps_state_bounded,
    ),
    ("forty_windows_open_at_once", forty_windows_open_at_once),
    (
        "typed_text_survives_streaming_and_edits",
        typed_text_survives_streaming_and_edits,
    ),
    (
        "a_long_session_of_clicks_and_resizes_stays_flat",
        a_long_session_of_clicks_and_resizes_stays_flat,
    ),
    (
        "rows_that_come_and_go_release_their_component_state",
        rows_that_come_and_go_release_their_component_state,
    ),
    (
        "hostile_sources_render_without_panicking",
        hostile_sources_render_without_panicking,
    ),
];

/// Cases that show an open issue, with its link: run with `--ignored`.
const IGNORED: &[(&str, &str, fn())] = &[
    (
        "the_views_with_an_open_accordion_stream_like_the_whole",
        "https://github.com/isonomic-org/isonomic-views/issues/125",
        the_views_with_an_open_accordion_stream_like_the_whole,
    ),
    (
        "a_slider_with_its_bounds_reversed_does_not_panic",
        "https://github.com/isonomic-org/isonomic-views/issues/124",
        a_slider_with_its_bounds_reversed_does_not_panic,
    ),
    (
        "a_number_input_with_its_bounds_reversed_does_not_panic",
        "https://github.com/isonomic-org/isonomic-views/issues/124",
        a_number_input_with_its_bounds_reversed_does_not_panic,
    ),
];

fn main() {
    qa_support::run("stress", CASES, IGNORED);
}
