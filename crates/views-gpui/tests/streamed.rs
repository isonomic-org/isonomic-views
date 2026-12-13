// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for props that reach a control after it is first drawn, and for the
//! names assistive technology reads: an accordion section marked `open` that streams in, a
//! placeholder after an edit or while streaming, and each control's `label` as its name.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

#[path = "layout_support/mod.rs"]
mod layout_support;

use layout_support::{Shown, run};
use ui::test::TestQueryExt;

const FAQ: &str = r#"<View version="0.1">
  <Accordion>
    <Section title="One"><Text>first body</Text></Section>
    <Section title="Two" open><Text>second body</Text></Section>
  </Accordion>
</View>"#;

/// Every text the pane shows, in document order.
fn shown_all(s: &mut Shown) -> Vec<String> {
    let pane = s.pane.clone();
    s.cx.update(|cx| {
        let p = pane.read(cx);
        p.runtime()
            .doc()
            .preorder()
            .into_iter()
            .filter_map(|id| p.shown(id).map(str::to_string))
            .collect()
    })
}

/// Given an accordion whose second section is marked `open`, when the view streams in a
/// line at a time with a frame after each, then that section is open, as when given whole.
fn a_section_marked_open_is_open_after_streaming() {
    let mut whole = Shown::open(FAQ, 720., 600.);
    let expected = shown_all(&mut whole);
    assert!(expected.iter().any(|t| t == "second body"), "{expected:?}");
    let mut s = Shown::open("", 720., 600.);
    for line in FAQ.split_inclusive('\n') {
        s.append(line);
    }
    assert_eq!(shown_all(&mut s), expected);
}

/// Given the corpus FAQ, when it streams in a tag at a time, then it shows what it shows
/// whole.
fn the_faq_streams_like_it_reads_whole() {
    let src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../corpus/faq.view"
    ))
    .expect("faq");
    let mut s = Shown::open("", 720., 900.);
    for piece in src.split_inclusive('>') {
        s.append(piece);
    }
    let mut whole = Shown::open(&src, 720., 900.);
    assert_eq!(shown_all(&mut s), shown_all(&mut whole));
}

/// Given an open accordion, when the reader closes the section marked `open` and more of the
/// view streams in, then it stays closed.
fn the_readers_toggle_wins_over_open() {
    let cut = FAQ.find("  </Accordion>").expect("cut");
    let mut s = Shown::open(&FAQ[..cut], 720., 600.);
    assert!(shown_all(&mut s).iter().any(|t| t == "second body"));
    let title = s.cx.update_window(s.h, |_, window, _| {
        let found = window.find_all_by_label("Two");
        found.first().map(|e| e.bounds().center())
    });
    let at = title.expect("window").expect("a section titled Two");
    s.drag(at, at);
    assert!(!shown_all(&mut s).iter().any(|t| t == "second body"));
    s.append(&FAQ[cut..]);
    assert!(!shown_all(&mut s).iter().any(|t| t == "second body"));
}

const FIELD: &str = r#"<View version="0.1" local={{ q: "", n: "" }}><TextField bind={local.q} placeholder="Search orders" /><TextArea bind={local.n} label="Notes" placeholder="Say more" /></View>"#;

fn placeholder(s: &mut Shown) -> String {
    let id = s.node("TextField", 0);
    let pane = s.pane.clone();
    s.cx.update(|cx| {
        let p = pane.read(cx);
        let input = p.input(id).expect("input");
        input.read(cx).presentation().placeholder().to_string()
    })
}

fn area_placeholder(s: &mut Shown) -> Option<String> {
    s.cx.update_window(s.h, |_, window, _| {
        let found = window.find_all_by_label("Notes");
        found
            .iter()
            .find_map(|e| e.placeholder().map(str::to_string))
    })
    .expect("window")
}

/// Given a text field and a text area, when an edit changes their placeholders, then the new
/// ones show and what the reader typed stays.
fn an_edited_placeholder_shows() {
    let mut s = Shown::open(FIELD, 720., 600.);
    assert_eq!(placeholder(&mut s), "Search orders");
    assert_eq!(area_placeholder(&mut s).as_deref(), Some("Say more"));
    s.edit("Search orders", "Find a customer");
    s.edit("Say more", "Tell us");
    assert_eq!(placeholder(&mut s), "Find a customer");
    assert_eq!(area_placeholder(&mut s).as_deref(), Some("Tell us"));
}

/// Given a text field first drawn while its placeholder is still arriving, when the rest
/// streams in, then the whole placeholder shows.
fn a_streamed_placeholder_shows_whole() {
    let mut s = Shown::open("", 720., 600.);
    let cut = FIELD.find("orders").expect("cut");
    s.append(&FIELD[..cut]);
    s.append(&FIELD[cut..]);
    assert_eq!(placeholder(&mut s), "Search orders");
}

const TAGS: [&str; 17] = [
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

/// Given one of each form control, each with a `label`, when the view is drawn, then each
/// can be found by its label, as assistive technology names it. The month picker's button
/// also says the month it holds.
fn every_labelled_control_has_its_label_as_its_accessible_name() {
    let attrs = |tag: &str| match tag {
        "TextField" | "TextArea" => "bind={local.t}",
        "NumberInput" | "Slider" => "bind={local.n}",
        "Checkbox" | "Switch" => "bind={local.on}",
        "Select" | "Combobox" | "SegmentedControl" | "RadioGroup" => {
            "bind={local.p} options={[\"a\", \"b\"]}"
        }
        "Rating" => "bind={local.r}",
        "DatePicker" => "bind={local.d}",
        "TimePicker" => "bind={local.h}",
        "MonthPicker" => "bind={local.m}",
        "TagInput" => "bind={local.tags}",
        "ColorPicker" => "bind={local.c}",
        _ => "bind={local.code}",
    };
    let controls: String = TAGS
        .iter()
        .map(|t| format!("<{t} {} label=\"Name of {t}\" />\n", attrs(t)))
        .collect();
    let src = format!(
        r#"<View version="0.1" local={{{{ t: "", n: 1, on: false, p: "a", r: 2, d: "2026-03-04", h: "09:30", m: "2026-03", tags: [], c: "blue", code: "" }}}}><Col class="gap-2">{controls}</Col></View>"#
    );
    let mut s = Shown::open(&src, 720., 2000.);
    let missing: Vec<&str> = TAGS
        .into_iter()
        .filter(|tag| {
            let name = format!("Name of {tag}");
            s.cx.update_window(s.h, |_, window, _| {
                let exact = !window.find_all_by_label(&name).is_empty();
                let spoken = format!("{name}: ");
                exact
                    || window
                        .elements()
                        .iter()
                        .any(|e| e.label().is_some_and(|l| l.starts_with(&spoken)))
            })
            .expect("window")
            .eq(&false)
        })
        .collect();
    assert!(missing.is_empty(), "no accessible name on {missing:?}");
}

/// Given a view, when its diagnostics are read on many frames, then the validator ran once;
/// each chunk streamed in and each edit runs it once more, and the report follows the source.
fn the_validator_runs_once_per_version() {
    let mut s = Shown::open(r#"<View version="0.1"><Txt>a</Txt>"#, 720., 600.);
    let read = |s: &mut Shown| {
        let pane = s.pane.clone();
        s.cx.update(|cx| {
            let p = pane.read(cx);
            (p.diagnostics().len(), p.validations())
        })
    };
    let (n, first) = read(&mut s);
    assert!(n > 0);
    for _ in 0..5 {
        s.frames();
        assert_eq!(read(&mut s), (n, first));
    }
    s.append("<Text>b</Text></View>");
    let (_, after) = read(&mut s);
    assert_eq!(after, first + 1);
    assert_eq!(read(&mut s).1, after);
    let pane = s.pane.clone();
    s.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            p.set_source(r#"<View version="0.1"><Text>a</Text></View>"#, cx)
        })
    });
    s.frames();
    assert_eq!(read(&mut s), (0, after + 1));
}

fn main() {
    run(
        "streamed",
        &[
            (
                "the_validator_runs_once_per_version",
                the_validator_runs_once_per_version,
            ),
            (
                "a_section_marked_open_is_open_after_streaming",
                a_section_marked_open_is_open_after_streaming,
            ),
            (
                "the_faq_streams_like_it_reads_whole",
                the_faq_streams_like_it_reads_whole,
            ),
            (
                "the_readers_toggle_wins_over_open",
                the_readers_toggle_wins_over_open,
            ),
            ("an_edited_placeholder_shows", an_edited_placeholder_shows),
            (
                "a_streamed_placeholder_shows_whole",
                a_streamed_placeholder_shows_whole,
            ),
            (
                "every_labelled_control_has_its_label_as_its_accessible_name",
                every_labelled_control_has_its_label_as_its_accessible_name,
            ),
        ],
    );
}
