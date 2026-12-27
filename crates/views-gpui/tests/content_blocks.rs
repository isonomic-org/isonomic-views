// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Quote`, `Figure`, `Empty`, `AvatarGroup`, an `Avatar`'s status dot and a read-only text
//! field, in a hidden window: the names they are read by, what they note as shown, and that
//! typing into a read-only field changes nothing.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::Role;

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>\n{body}\n</View>")
}

/// The accessible names of the elements of `role` the last frame drew, sorted.
fn named(s: &mut Shown, role: Role) -> Vec<String> {
    let mut out: Vec<String> =
        s.cx.update_window(s.h, |_, window, _| {
            ui::base::test_support::snapshots(window)
                .into_iter()
                .filter(|e| e.role() == Some(role))
                .filter_map(|e| e.label().map(str::to_string))
                .collect()
        })
        .expect("window");
    out.sort();
    out
}

/// Given quotes three deep, one with an attribution, when the view is drawn, then each is a
/// blockquote, the attributed one is named by it, and the attribution is what it notes.
fn quotes_nest_and_are_named_by_their_attribution() {
    let mut s = Shown::of(view(
        "",
        r#"<Quote cite="Ada Lovelace"><Quote><Quote><Text>Deep</Text></Quote></Quote></Quote>
<Quote />"#,
    ));
    assert_eq!(s.nodes("Quote").len(), 4);
    assert!((0..4).all(|i| s.is_drawn("Quote", i)));
    assert_eq!(named(&mut s, Role::Blockquote), ["Quote, Ada Lovelace"]);
    assert_eq!(s.shown("Quote", 0), "Ada Lovelace");
    assert_eq!(s.shown("Text", 0), "Deep");
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given figures with a label and a caption, a caption only and neither, when drawn, then
/// the captioned ones are figures named by their caption and the bare one has no name.
fn a_figure_is_named_by_its_caption() {
    let mut s = Shown::of(view(
        "",
        r#"<Figure label="Figure 1" caption="Sales by month"><Text>chart</Text></Figure>
<Figure caption={"A caption much longer than the figure is wide, " + repeat("so it wraps ", 20)}><Text>x</Text></Figure>
<Figure><Text>bare</Text></Figure>"#,
    ));
    let names = named(&mut s, Role::Figure);
    assert_eq!(names.len(), 2, "{names:?}");
    assert!(names.contains(&"Figure 1: Sales by month".to_string()));
    assert_eq!(s.shown("Figure", 0), "Figure 1: Sales by month");
    assert!(s.is_drawn("Figure", 2));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given an `Empty` with an action, when its button is pressed, then the action runs, and
/// the empty state is a status named by its title and description.
fn an_empty_state_is_a_status_with_an_action() {
    let mut s = Shown::of(view(
        "items: []",
        r#"<If when={len(local.items) > 0}><Text>{len(local.items)} items</Text></If>
<Else><Empty icon="search" title="No matches" description="Nothing fits the filter."><Button onClick={append(local.items, 1)}>Add one</Button></Empty></Else>"#,
    ));
    assert_eq!(
        named(&mut s, Role::Status),
        ["No matches. Nothing fits the filter."]
    );
    s.press("Button", 0);
    assert_eq!(s.local("items"), nums(&[1.0]));
    assert!(!s.is_drawn("Empty", 0), "the empty state went");
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given groups of one and of a hundred, when drawn, then each is a group named by the
/// people shown and how many more there are.
fn an_avatar_group_says_how_many_more() {
    let mut s = Shown::of(view(
        "",
        r#"<AvatarGroup items={["Ada Lovelace"]} />
<AvatarGroup items={map(range(100), i => {name: "P" + i})} max={3} size="sm" />
<AvatarGroup items={[{name: "Grace Hopper"}, "", "Alan Turing"]} max={2} />
<AvatarGroup items={["A", "B", "C"]} max={2} />"#,
    ));
    let names = named(&mut s, Role::Group);
    assert!(names.contains(&"Ada Lovelace".to_string()), "{names:?}");
    assert!(
        names.contains(&"P0, P1, P2 and 97 more".to_string()),
        "{names:?}"
    );
    assert!(
        names.contains(&"Grace Hopper and 1 more".to_string()),
        "{names:?}"
    );
    assert!(names.contains(&"A, B and 1 more".to_string()), "{names:?}");
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given an avatar with a status, when drawn, then it is read with the status; an avatar
/// with no status or an unknown one is drawn as before.
fn a_status_dot_names_the_status() {
    let mut s = Shown::of(view(
        "",
        r#"<Avatar name="Ada Lovelace" status="online" />
<Avatar name="Alan Turing" />"#,
    ));
    assert!(
        named(&mut s, Role::Image).contains(&"Ada Lovelace, online".to_string()),
        "{:?}",
        named(&mut s, Role::Image)
    );
    let plain = Shown::of(view("", r#"<Avatar name="Alan Turing" />"#)).picture();
    let unknown = Shown::of(view("", r#"<Avatar name="Alan Turing" status={"gone"} />"#)).picture();
    assert_eq!(plain, unknown);
}

/// Given read-only text fields, when the reader types into them, then nothing changes.
fn typing_into_a_read_only_field_changes_nothing() {
    let mut s = Shown::of(view(
        "t: \"kept\", a: \"area\"",
        r#"<TextField label="Code" bind={local.t} readOnly={true} />
<TextArea label="Notes" bind={local.a} readOnly={true} />"#,
    ));
    s.focus("TextField", 0);
    s.type_text("xyz");
    assert_eq!(s.local("t"), Value::str("kept"));
    s.focus("TextArea", 0);
    s.type_text("xyz");
    assert_eq!(s.local("a"), Value::str("area"));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

fn main() {
    runner::run(
        "content_blocks",
        &[
            (
                "quotes_nest_and_are_named_by_their_attribution",
                quotes_nest_and_are_named_by_their_attribution,
            ),
            (
                "a_figure_is_named_by_its_caption",
                a_figure_is_named_by_its_caption,
            ),
            (
                "an_empty_state_is_a_status_with_an_action",
                an_empty_state_is_a_status_with_an_action,
            ),
            (
                "an_avatar_group_says_how_many_more",
                an_avatar_group_says_how_many_more,
            ),
            (
                "a_status_dot_names_the_status",
                a_status_dot_names_the_status,
            ),
            (
                "typing_into_a_read_only_field_changes_nothing",
                typing_into_a_read_only_field_changes_nothing,
            ),
        ],
    );
}
