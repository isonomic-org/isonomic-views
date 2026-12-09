// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The help text (`description`) and the `error` of the form controls in a hidden window:
//! the help shows under the control while there is no error; an error that is not null,
//! empty or blank takes its place; and a field in a `Form` reports a broken rule the same way.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>{body}</View>")
}

/// The controls checked here, each bound to a value of its kind, with help text and an
/// error read from `local.e`.
const CONTROLS: [(&str, &str); 7] = [
    ("NumberInput", "bind={local.n}"),
    ("Switch", "bind={local.b} label=\"On\""),
    (
        "SegmentedControl",
        "bind={local.s} options={[\"a\", \"b\"]}",
    ),
    ("RadioGroup", "bind={local.s} options={[\"a\", \"b\"]}"),
    ("TimePicker", "bind={local.t}"),
    ("TagInput", "bind={local.l}"),
    ("ColorPicker", "bind={local.c}"),
];

const LOCAL: &str = "n: 1, b: false, s: \"a\", t: \"09:30\", l: [], c: null, e: null";

fn note(s: &mut Shown, tag: &str) -> (Option<String>, Option<String>) {
    let n = s
        .note(tag, 0)
        .unwrap_or_else(|| panic!("{tag} drew no note"));
    (n.description, n.error)
}

fn each_control_shows_its_help_until_there_is_an_error() {
    for (tag, attrs) in CONTROLS {
        let mut s = Shown::of(view(
            LOCAL,
            &format!("<{tag} {attrs} description=\"Help.\" error={{local.e}} />"),
        ));
        assert_eq!(s.codes(), Vec::<String>::new(), "{tag}");
        for blank in [Value::Null, Value::str(""), Value::str("   ")] {
            s.set("local.e", blank.clone());
            assert_eq!(
                note(&mut s, tag),
                (Some("Help.".into()), None),
                "{tag} with {blank:?}"
            );
        }
        s.set("local.e", Value::str("Wrong."));
        let (_, error) = note(&mut s, tag);
        assert_eq!(error.as_deref(), Some("Wrong."), "{tag}");
        // Back to nothing wrong: the help shows again.
        s.set("local.e", Value::Null);
        assert_eq!(note(&mut s, tag), (Some("Help.".into()), None), "{tag}");
    }
}

/// The error line is drawn in place of the help: the window draws the same with help and
/// an error as with the error alone, and differently with the help alone.
fn the_error_takes_the_place_of_the_help_text() {
    let picture = |s: &mut Shown| {
        let img = s.cx.capture_screenshot(s.h).expect("capture");
        img.pixels().fold(17u64, |h, p| {
            h.wrapping_mul(1_000_003)
                .wrapping_add(u64::from(u32::from_le_bytes(p.0)))
        })
    };
    for (tag, attrs) in CONTROLS {
        let mut both = Shown::of(view(
            LOCAL,
            &format!("<{tag} {attrs} description=\"Help.\" error=\"Wrong.\" />"),
        ));
        let mut alone = Shown::of(view(LOCAL, &format!("<{tag} {attrs} error=\"Wrong.\" />")));
        let mut help = Shown::of(view(
            LOCAL,
            &format!("<{tag} {attrs} description=\"Help.\" />"),
        ));
        let (a, b, c) = (picture(&mut both), picture(&mut alone), picture(&mut help));
        assert_eq!(a, b, "{tag}: the help is not drawn beside the error");
        assert_ne!(a, c, "{tag}: the error is drawn");
    }
}

/// Help text for a number field and a radio group; a long help is kept whole, not cut.
fn help_text_shows_under_a_number_field_and_a_radio_group() {
    let long = "A long line of help that goes on past the width of the window so that it has to wrap onto a second line under the field.";
    let mut s = Shown::of(view(
        "n: 3, s: null",
        &format!(
            "<NumberInput bind={{local.n}} label=\"Seats\" description=\"How many seats.\" /><RadioGroup bind={{local.s}} options={{[\"a\", \"b\"]}} label=\"Plan\" description=\"{long}\" />"
        ),
    ));
    assert_eq!(
        note(&mut s, "NumberInput"),
        (Some("How many seats.".into()), None)
    );
    assert_eq!(note(&mut s, "RadioGroup"), (Some(long.into()), None));
    assert_eq!(s.codes(), Vec::<String>::new());
}

fn main() {
    runner::run(
        "field_notes",
        &[
            (
                "each_control_shows_its_help_until_there_is_an_error",
                each_control_shows_its_help_until_there_is_an_error,
            ),
            (
                "the_error_takes_the_place_of_the_help_text",
                the_error_takes_the_place_of_the_help_text,
            ),
            (
                "help_text_shows_under_a_number_field_and_a_radio_group",
                help_text_shows_under_a_number_field_and_a_radio_group,
            ),
        ],
    );
}
