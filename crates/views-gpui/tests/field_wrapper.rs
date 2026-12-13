// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Field` in a hidden window: a label, help and error around any content, the label as the
//! group's name, and an error that stops the submit of the form around it. Also the
//! `Slider` props that change what it draws: `range`, `marks` and `showValue`.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::Role;

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>{body}</View>")
}

const SIZE: &str = "<Field label=\"Size\" description=\"Width and height.\" required \
     error={local.w * local.h > 100 ? \"Too large.\" : null}>\
     <Row><NumberInput bind={local.w} label=\"Width\" /><NumberInput bind={local.h} label=\"Height\" /></Row>\
     </Field>";

fn a_field_shows_its_help_until_its_error() {
    let mut s = Shown::of(view("w: 5, h: 5", SIZE));
    assert_eq!(s.codes(), Vec::<String>::new());
    let n = s.note("Field", 0).expect("a note");
    assert!(n.required);
    assert_eq!(
        (n.description.as_deref(), n.error),
        (Some("Width and height."), None)
    );
    s.set("local.w", Value::Num(50.0));
    let n = s.note("Field", 0).expect("a note");
    assert_eq!(n.error.as_deref(), Some("Too large."));
}

fn the_label_names_the_group() {
    let mut s = Shown::of(view("w: 5, h: 5", SIZE));
    let names: Vec<String> = s.window(|w, _| {
        w.find_all_by_role(Role::Group)
            .iter()
            .filter_map(|g| g.label().map(str::to_string))
            .collect()
    });
    assert!(names.iter().any(|n| n == "Size"), "{names:?}");
}

fn an_error_on_a_field_stops_the_submit() {
    let mut s = Shown::of(view(
        "w: 50, h: 5, sent: 0",
        &format!(
            "<Form onSubmit={{set(local.sent, local.sent + 1)}}>{SIZE}\
             <Button type=\"submit\">Go</Button></Form>"
        ),
    ));
    s.press_button(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    s.set("local.w", Value::Num(5.0));
    s.press_button(0);
    assert_eq!(s.local("sent"), Value::Num(1.0));
}

fn a_range_slider_moves_each_end_and_stores_both() {
    let mut s = Shown::of(view(
        "r: {start: 20, end: 60}",
        "<Slider bind={local.r} range step={10} label=\"Price\" />",
    ));
    assert_eq!(s.codes(), Vec::<String>::new());
    assert_eq!(s.shown("Slider", 0), "20 – 60");
    // A key moves one thumb by the step; both ends are stored.
    s.tab();
    s.key("right");
    let r = s.local("r");
    assert_eq!(
        (r.field("start"), r.field("end")),
        (Value::Num(20.0), Value::Num(70.0))
    );
    // A missing end is the range's own.
    s.set("local.r", Value::Null);
    assert_eq!(s.shown("Slider", 0), "0 – 100");
}

fn marks_and_show_value_change_what_a_slider_draws() {
    let mut s = Shown::of(view(
        "n: 40",
        "<Slider bind={local.n} marks={[0, {value: 50, label: \"Half\"}, 300]} showValue={false} />\
         <Slider bind={local.n} />",
    ));
    assert_eq!(s.codes(), Vec::<String>::new());
    // Both show the same value; only the second writes it beside the track.
    assert_eq!(s.shown("Slider", 0), "40");
    let a = s.window(|w, _| w.find_all_by_role(Role::Slider)[0].bounds().size.width);
    let b = s.window(|w, _| w.find_all_by_role(Role::Slider)[1].bounds().size.width);
    assert!(a > b, "{a:?} {b:?}");
}

fn main() {
    runner::run(
        "field_wrapper",
        &[
            (
                "a_field_shows_its_help_until_its_error",
                a_field_shows_its_help_until_its_error,
            ),
            ("the_label_names_the_group", the_label_names_the_group),
            (
                "an_error_on_a_field_stops_the_submit",
                an_error_on_a_field_stops_the_submit,
            ),
            (
                "a_range_slider_moves_each_end_and_stores_both",
                a_range_slider_moves_each_end_and_stores_both,
            ),
            (
                "marks_and_show_value_change_what_a_slider_draws",
                marks_and_show_value_change_what_a_slider_draws,
            ),
        ],
    );
}
