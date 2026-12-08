// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless stress and keyboard tests for the renderer: every corpus view streamed in small
//! chunks with a frame after each, rapid replacement of the source, many windows at once,
//! typed text across streaming and edits, a session of resizes and clicks, rows that come
//! and go, and moving through a form with the keyboard.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.
//! Cases that show an open issue run only with `--ignored`; each names its issue.

mod layout_support;

use std::time::Instant;

use layout_support::{Gen, Shown};
use ui::{
    Focusable,
    component::input::InputEvent,
    test::{TestQueryExt, TestWindowExt},
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, MemoryStore};

fn corpus() -> Vec<(String, String)> {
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

fn with_fixtures(src: &str, w: f32, h: f32) -> Shown {
    let src = src.to_string();
    Shown::with(
        move || {
            ViewPane::with_host(
                &src,
                std::rc::Rc::new(FixtureHost::default()),
                MemoryStore::handle(),
                Limits::default(),
            )
        },
        w,
        h,
    )
}

/// What every node shows, in document order.
fn shown_all(s: &mut Shown) -> Vec<(NodeId, String)> {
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

fn draw(s: &mut Shown) {
    s.cx.update_window(s.h, |_, window, cx| window.render_frame(cx))
        .expect("frame");
}

/// Views that stream to a different result because of an open issue (ACCORDION_ISSUE).
const STREAM_KNOWN: &[&str] = &["faq", "photosynthesis-explainer", "release-notes"];

fn every_corpus_view_streams_in_small_chunks_with_a_frame_after_each() {
    let mut g = Gen::new(7);
    for (name, src) in corpus() {
        if STREAM_KNOWN.contains(&name.as_str()) {
            continue;
        }
        let mut s = with_fixtures("", 720., 900.);
        let t = Instant::now();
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
        let took = t.elapsed();
        let mut whole = with_fixtures(&src, 720., 900.);
        assert_eq!(
            streamed,
            shown_all(&mut whole),
            "{name}: streamed differs from whole"
        );
        eprintln!("{name}: {} bytes streamed in {took:?}", src.len());
    }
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
    let t = Instant::now();
    let mut open = Vec::new();
    for (_, src) in views.iter().cycle().take(40) {
        open.push(with_fixtures(src, 480., 640.));
    }
    for s in &mut open {
        s.frames();
    }
    eprintln!("40 windows: {:?}", t.elapsed());
}

const TYPED: &str = r#"<View version="0.1" local={{ note: "" }}>
  <Col class="gap-2">
    <TextField bind={local.note} label="Note" />
    <Text>Typed: {local.note}</Text>
"#;

fn typed_text_survives_streaming_and_edits() {
    let mut s = Shown::open(TYPED, 720., 600.);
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
    let mut s = Shown::open(COUNTER, 720., 600.);
    let button = s.eid("Button", 0);
    let widths = [320., 500., 800., 1100., 700., 470.];
    let mut times = Vec::new();
    for round in 0..300 {
        let t = Instant::now();
        s.click(button.clone());
        if round % 10 == 0 {
            let w = widths[(round / 10) % widths.len()];
            s.resize(w, 600.);
        }
        if round % 50 == 49 {
            times.push(t.elapsed().as_micros());
        }
    }
    eprintln!("click with frames, every 50 rounds (us): {times:?}");
    assert_eq!(s.get(&["local", "n"]), Value::Num(300.0));
    assert!(
        times.last().unwrap() < &(times[0] * 4 + 5_000),
        "the session slows: {times:?}"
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
    let mut s = Shown::open(ROWS, 720., 900.);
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

const FORM: &str = r#"<View version="0.1" local={{ a: "", b: "", ok: false, presses: 0 }}>
  <Col class="gap-2">
    <TextField bind={local.a} label="First" />
    <TextField bind={local.b} label="Second" />
    <Checkbox bind={local.ok} label="Agree" />
    <Button onClick={set(local.presses, local.presses + 1)}>Send</Button>
  </Col>
</View>"#;

/// Which of the fields has the focus: its index, or none.
fn focused_field(s: &mut Shown, fields: &[NodeId]) -> Option<usize> {
    let pane = s.pane.clone();
    let fields = fields.to_vec();
    s.cx.update_window(s.h, move |_, window, cx| {
        let p = pane.read(cx);
        fields.iter().position(|id| {
            p.input(*id)
                .is_some_and(|i| i.read(cx).focus_handle(cx).is_focused(window))
        })
    })
    .expect("window")
}

/// Put the focus in a field, as a click in it does.
fn focus_field(s: &mut Shown, id: NodeId) {
    let pane = s.pane.clone();
    s.window(move |window, cx| {
        let input = pane.read(cx).input(id).expect("input");
        input.update(cx, |st, cx| st.focus(window, cx));
    });
}

fn tab_moves_through_the_fields_in_order() {
    let mut s = Shown::open(FORM, 720., 600.);
    let fields = [s.node("TextField", 0), s.node("TextField", 1)];
    focus_field(&mut s, fields[0]);
    assert_eq!(focused_field(&mut s, &fields), Some(0));
    s.press("tab");
    assert_eq!(
        focused_field(&mut s, &fields),
        Some(1),
        "tab goes to the next field"
    );
    s.press("shift-tab");
    assert_eq!(
        focused_field(&mut s, &fields),
        Some(0),
        "shift-tab goes back"
    );
}

fn a_focused_checkbox_and_button_answer_the_keyboard() {
    let mut s = Shown::open(FORM, 720., 600.);
    let fields = [s.node("TextField", 0), s.node("TextField", 1)];
    focus_field(&mut s, fields[1]);
    // Past the second field: the checkbox, then the button.
    s.press("tab");
    s.press("space");
    let ok = s.get(&["local", "ok"]);
    s.press("tab");
    s.press("enter");
    s.press("space");
    let presses = s.get(&["local", "presses"]);
    eprintln!("checkbox after space: {ok:?}; button presses after enter and space: {presses:?}");
    assert_eq!(ok, Value::Bool(true), "space toggles the focused checkbox");
    assert_eq!(
        presses,
        Value::Num(2.0),
        "enter and space press the focused button"
    );
}

const FAQ: &str = r#"<View version="0.1">
  <Accordion>
    <Section title="One"><Text>first body</Text></Section>
    <Section title="Two" open><Text>second body</Text></Section>
  </Accordion>
</View>"#;

/// A section marked `open` is open whether the view arrives whole or streamed.
fn a_section_marked_open_is_open_after_streaming() {
    let mut whole = Shown::open(FAQ, 720., 600.);
    let expected = shown_all(&mut whole);
    assert!(
        expected.iter().any(|(_, t)| t == "second body"),
        "{expected:?}"
    );
    let mut s = Shown::open("", 720., 600.);
    for line in FAQ.split_inclusive('\n') {
        s.append(line);
    }
    assert_eq!(shown_all(&mut s), expected);
}

const FIELD: &str = r#"<View version="0.1" local={{ q: "" }}><TextField bind={local.q} placeholder="Search orders" /></View>"#;

fn placeholder(s: &mut Shown) -> String {
    let id = s.node("TextField", 0);
    let pane = s.pane.clone();
    s.cx.update(|cx| {
        let p = pane.read(cx);
        p.input(id)
            .expect("input")
            .read(cx)
            .presentation()
            .placeholder()
            .to_string()
    })
}

/// An edit to a field's placeholder shows, as an edit to any other prop does.
fn an_edited_placeholder_shows() {
    let mut s = Shown::open(FIELD, 720., 600.);
    assert_eq!(placeholder(&mut s), "Search orders");
    s.edit("Search orders", "Find a customer");
    assert_eq!(placeholder(&mut s), "Find a customer");
}

/// A placeholder that arrives in pieces shows whole.
fn a_streamed_placeholder_shows_whole() {
    let mut s = Shown::open("", 720., 600.);
    let cut = FIELD.find("orders").expect("cut");
    s.append(&FIELD[..cut]);
    s.append(&FIELD[cut..]);
    assert_eq!(placeholder(&mut s), "Search orders");
}

/// Every control a reader can operate has an accessible name.
fn controls_carry_their_labels_for_assistive_technology() {
    let mut s = Shown::open(FORM, 720., 600.);
    let missing: Vec<&str> = ["First", "Second", "Agree", "Send"]
        .into_iter()
        .filter(|label| {
            s.cx.update_window(s.h, |_, window, _| {
                window.find_all_by_label(label).is_empty()
            })
            .expect("window")
        })
        .collect();
    assert!(missing.is_empty(), "nothing is labelled {missing:?}");
}

const LABELLED: &str = r#"<View version="0.1" local={{ t: "", n: 1, on: false, s: "a", d: "2026-03-04", h: "09:30", m: "2026-03", tags: [], c: "blue", code: "", r: 2, p: "a" }}>
  <Col class="gap-2">
    <TextField bind={local.t} label="Name of TextField" />
    <TextArea bind={local.t} label="Name of TextArea" />
    <NumberInput bind={local.n} label="Name of NumberInput" />
    <Checkbox bind={local.on} label="Name of Checkbox" />
    <Switch bind={local.on} label="Name of Switch" />
    <Slider bind={local.n} label="Name of Slider" />
    <Select bind={local.s} options={["a", "b"]} label="Name of Select" />
    <Combobox bind={local.s} options={["a", "b"]} label="Name of Combobox" />
    <SegmentedControl bind={local.p} options={["a", "b"]} label="Name of SegmentedControl" />
    <RadioGroup bind={local.p} options={["a", "b"]} label="Name of RadioGroup" />
    <Rating bind={local.r} label="Name of Rating" />
    <DatePicker bind={local.d} label="Name of DatePicker" />
    <TimePicker bind={local.h} label="Name of TimePicker" />
    <MonthPicker bind={local.m} label="Name of MonthPicker" />
    <TagInput bind={local.tags} label="Name of TagInput" />
    <ColorPicker bind={local.c} label="Name of ColorPicker" />
    <CodeInput bind={local.code} label="Name of CodeInput" />
  </Col>
</View>"#;

/// Every form control's `label` is its accessible name.
fn every_labelled_control_has_its_label_as_its_accessible_name() {
    let mut s = Shown::open(LABELLED, 720., 1600.);
    let tags = [
        "TextField",
        "TextArea",
        "NumberInput",
        "Checkbox",
        "Switch",
        "Slider",
        "Select",
        "Combobox",
        "SegmentedControl",
        "RadioGroup",
        "Rating",
        "DatePicker",
        "TimePicker",
        "MonthPicker",
        "TagInput",
        "ColorPicker",
        "CodeInput",
    ];
    let missing: Vec<&str> = tags
        .into_iter()
        .filter(|tag| {
            let label = format!("Name of {tag}");
            s.cx.update_window(s.h, |_, window, _| {
                window.find_all_by_label(&label).is_empty()
            })
            .expect("window")
        })
        .collect();
    assert!(missing.is_empty(), "no accessible name on {missing:?}");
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
        let mut s = Shown::open(&src, 720., 400.);
        s.frames();
    }
}

/// A number typed into a field whose bounds are the wrong way round is stored, not a panic.
fn a_number_input_with_its_bounds_reversed_does_not_panic() {
    let src = "<View version=\"0.1\" local={{ x: 3 }}><NumberInput bind={local.x} min={10} max={1} /></View>";
    let mut s = Shown::open(src, 720., 400.);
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

fn faq_streams_like_it_reads_whole() {
    let src = corpus()
        .into_iter()
        .find(|(n, _)| n == "faq")
        .expect("faq")
        .1;
    let mut s = with_fixtures("", 720., 900.);
    for piece in src.split_inclusive('>') {
        s.append(piece);
    }
    let mut whole = with_fixtures(&src, 720., 900.);
    assert_eq!(shown_all(&mut s), shown_all(&mut whole));
}

type Case = (&'static str, fn());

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
        "tab_moves_through_the_fields_in_order",
        tab_moves_through_the_fields_in_order,
    ),
    (
        "a_focused_checkbox_and_button_answer_the_keyboard",
        a_focused_checkbox_and_button_answer_the_keyboard,
    ),
    (
        "hostile_sources_render_without_panicking",
        hostile_sources_render_without_panicking,
    ),
];

/// Cases that show an open issue, with its link: run with `--ignored`.
const IGNORED: &[(&str, &str, fn())] = &[
    (
        "a_section_marked_open_is_open_after_streaming",
        "ACCORDION_ISSUE",
        a_section_marked_open_is_open_after_streaming,
    ),
    (
        "an_edited_placeholder_shows",
        "PLACEHOLDER_ISSUE",
        an_edited_placeholder_shows,
    ),
    (
        "a_streamed_placeholder_shows_whole",
        "PLACEHOLDER_ISSUE",
        a_streamed_placeholder_shows_whole,
    ),
    (
        "controls_carry_their_labels_for_assistive_technology",
        "LABEL_ISSUE",
        controls_carry_their_labels_for_assistive_technology,
    ),
    (
        "every_labelled_control_has_its_label_as_its_accessible_name",
        "LABEL_ISSUE",
        every_labelled_control_has_its_label_as_its_accessible_name,
    ),
    (
        "a_slider_with_its_bounds_reversed_does_not_panic",
        "BOUNDS_ISSUE",
        a_slider_with_its_bounds_reversed_does_not_panic,
    ),
    (
        "a_number_input_with_its_bounds_reversed_does_not_panic",
        "BOUNDS_ISSUE",
        a_number_input_with_its_bounds_reversed_does_not_panic,
    ),
    (
        "faq_streams_like_it_reads_whole",
        "ACCORDION_ISSUE",
        faq_streams_like_it_reads_whole,
    ),
];

fn main() {
    if std::env::args().any(|a| a == "--ignored") {
        let cases: Vec<Case> = IGNORED.iter().map(|(n, _, f)| (*n, *f)).collect();
        layout_support::run("stress (ignored)", &cases);
    } else {
        for (name, issue, _) in IGNORED {
            println!("case {name} ... ignored, {issue}");
        }
        layout_support::run("stress", CASES);
    }
}
