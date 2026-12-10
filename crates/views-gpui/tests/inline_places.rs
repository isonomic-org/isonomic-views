// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Inline tags outside `Text`: in a callout, in list items, in table cells, in a card's
//! title, in a stat's label, in a badge and on a button. Each is drawn as `Text` draws it,
//! read here through the window's selection and the text each node reports; a link inside
//! runs its actions with its item in scope. Labels of controls are never selectable.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

mod cell_support;
#[path = "layout_support/mod.rs"]
mod layout_support;
mod runner;

use cell_support::{Shown, view};
use ui::Role;
use views_expr::Value;

/// Click along the line whose top is near `y` from the left, a few pixels at a time, until
/// `done` holds; false when the end of the line is reached first. `find_y` finds the first
/// height that selects a line, so the clicks go a little below it, inside the line.
fn click_along(s: &mut Shown, y: f32, mut done: impl FnMut(&mut Shown) -> bool) -> bool {
    let y = y + 6.;
    let mut x = 4.;
    while x < s.w - 8. {
        s.click(x, y);
        s.frames();
        if done(s) {
            return true;
        }
        x += 4.;
    }
    false
}

/// Given a callout with a title and inline tags between two paragraphs, when the whole view
/// is selected, then its title and its text are copied in their place, the title on its own
/// line, and the callout reports its plain text and has the note role.
fn a_callout_is_selected_in_its_place_with_its_title() {
    let mut s = Shown::new(&view(
        "",
        "<Text>Before</Text>\n<Callout tone=\"warning\" title=\"Heads up\">Prices <Strong>change</Strong> in <Em>May</Em>.</Callout>",
    ));
    assert_eq!(s.codes(), Vec::<String>::new());
    assert_eq!(s.lines(), ["Before", "Heads up", "Prices change in May."]);
    assert_eq!(s.note("Callout").as_deref(), Some("Prices change in May."));
    assert_eq!(s.roles(Role::Note), 1);
}

/// Given a callout marked `select-none`, when the view is selected, then neither its title
/// nor its text is.
fn a_select_none_callout_is_left_out_of_the_selection() {
    let mut s = Shown::new(&view(
        "",
        "<Text>Before</Text>\n<Callout class=\"select-none\" title=\"Heads up\">Not this.</Callout>",
    ));
    assert_eq!(s.lines(), ["Before"]);
}

/// Given a link inside a callout, when it is clicked, then its actions run once.
fn a_link_in_a_callout_runs_its_actions() {
    let mut s = Shown::new(&view(
        "n: 0",
        "<Callout>Read <Link onClick={set(local.n, local.n + 1)}>the terms</Link> now.</Callout>",
    ));
    let y = s
        .find_y("Read the terms")
        .expect("the callout text is selectable");
    assert!(click_along(&mut s, y, |s| s.local("n") != Value::Num(0.0)));
    assert_eq!(s.local("n"), Value::Num(1.0));
}

const PEOPLE: &str =
    r#"people: [{title: "Ada", role: "Engineer"}, {title: "Lin", role: "Designer"}], picked: """#;

/// Given a list whose children style each item, when drawn, then each item's line is the
/// children with that item in scope, its description still under it.
fn list_children_draw_each_item_with_its_item() {
    let mut s = Shown::new(&view(
        PEOPLE,
        "<List items={[{title: \"Ada\", description: \"Engineer\"}, {title: \"Lin\"}]}><Strong>{item.title}</Strong> is number {index + 1}</List>",
    ));
    assert_eq!(s.codes(), Vec::<String>::new());
    assert_eq!(
        s.lines(),
        ["Ada is number 1", "Engineer", "Lin is number 2"]
    );
}

/// Given a link in each list item, when the second item's link is clicked, then its action
/// sees the second item.
fn a_link_in_a_list_item_sees_its_item() {
    let mut s = Shown::new(&view(
        PEOPLE,
        "<List items={local.people}>{item.title}: <Link onClick={set(local.picked, item.role)}>pick</Link></List>",
    ));
    assert_eq!(s.lines(), ["Ada: pick", "Lin: pick"]);
    let y = s.find_y("Lin: pick").expect("the second item");
    let hit = click_along(&mut s, y, |s| s.local("picked") != Value::str(""));
    assert!(hit, "{:?}", s.diagnostics());
    assert_eq!(s.local("picked"), Value::str("Designer"));
}

/// Given a table column of text and inline tags, when drawn, then each cell is the template
/// for its row, a value holding a tag is shown as written, and a link in a cell runs its
/// action for its row and not the row's own click.
fn a_table_column_draws_inline_tags_per_row() {
    let mut s = Shown::new(&view(
        r#"rows: [{name: "Ada"}, {name: "<Strong>Lin</Strong>"}], picked: "", clicks: 0"#,
        "<Table rows={local.rows} onRowClick={set(local.clicks, local.clicks + 1)}><Column label=\"Who\"><Strong>{row.name}</Strong> <Link onClick={set(local.picked, row.name)}>open</Link></Column></Table>",
    ));
    assert_eq!(s.codes(), Vec::<String>::new());
    assert_eq!(s.lines(), ["Who", "Ada open", "<Strong>Lin</Strong> open"]);
    let y = s.find_y("Ada open").expect("the first row");
    // The row's clicks before the press that followed the link, and after it.
    let (mut before, mut after) = (Value::Null, Value::Null);
    assert!(click_along(&mut s, y, |s| {
        let now = s.local("clicks");
        let followed = s.local("picked") != Value::str("");
        if followed {
            after = now;
        } else {
            before = now;
        }
        followed
    }));
    assert_eq!(s.local("picked"), Value::str("Ada"));
    assert!(
        before != Value::Num(0.0),
        "a press beside the link is a row click"
    );
    assert_eq!(after, before, "the press on the link is no row click");
}

/// Given a link above a clickable table that hides itself when followed, so the table moves
/// up under the pointer, when the reader then clicks again at the same point, then that is a
/// row click: a followed link outside a row takes no later click from any row.
fn a_row_click_where_a_link_was_followed_still_runs() {
    // A link long enough to wrap over the place where the second row is drawn once it is gone.
    let words = "hide this ".repeat(60);
    let src = |hide: bool| {
        view(
            &format!(r#"rows: [{{name: "Ada"}}, {{name: "Lin"}}], hide: {hide}, clicks: 0"#),
            &format!(
                "<If when={{!local.hide}}><Text><Link onClick={{set(local.hide, true)}}>{words}</Link></Text></If>\n<Table rows={{local.rows}} onRowClick={{set(local.clicks, local.clicks + 1)}} />"
            ),
        )
    };
    let y = Shown::new(&src(true))
        .find_y("Lin")
        .expect("the second row")
        + 6.;
    let mut s = Shown::new(&src(false));
    // Inside the link's wrapped text there, and inside the row's first cell later.
    let x = 40.;
    let line = s.line_at(y);
    assert!(line.contains("hide"), "the link is at {y}: {line:?}");
    s.click(x, y);
    s.frames();
    assert_eq!(s.local("hide"), Value::Bool(true), "the link was followed");
    assert_eq!(s.local("clicks"), Value::Num(0.0));
    assert!(
        s.line_at(y).starts_with("Lin"),
        "the row is under the pointer now"
    );
    s.click(x, y);
    s.frames();
    assert_eq!(s.local("clicks"), Value::Num(1.0), "the row click runs");
}

/// Given two paragraphs with a link each, when the first one's link is clicked, then it is
/// followed: the release the other paragraph sees outside itself does not let it go.
fn a_link_is_followed_with_another_linked_paragraph_below() {
    let mut s = Shown::new(&view(
        "picked: \"\"",
        "<Text>Ada: <Link onClick={set(local.picked, \"a\")}>pick</Link></Text>\n<Text>Lin: <Link onClick={set(local.picked, \"b\")}>pick</Link></Text>",
    ));
    let y = s.find_y("Ada: pick").expect("the first paragraph");
    assert!(click_along(&mut s, y, |s| s.local("picked") != Value::str("")));
    assert_eq!(s.local("picked"), Value::str("a"));
}

/// Given a card with a `Title` and a `title`, when drawn, then the `Title` with its inline
/// tags is the heading and the prop is reported as ignored.
fn a_card_title_part_takes_the_place_of_title() {
    let mut s = Shown::new(&view(
        "",
        "<Card title=\"Plain\" description=\"Under it\"><Title>Plan <Em>Pro</Em></Title><Text>Body</Text></Card>",
    ));
    assert_eq!(s.lines(), ["Plan Pro", "Under it", "Body"]);
    assert_eq!(s.codes(), ["ignored-prop"]);
    assert_eq!(s.note("Title").as_deref(), Some("Plan Pro"));
}

/// Given a stat with a `Label`, when drawn, then the label with its style tags is selected
/// before the value, and a link in it would be drawn as text.
fn a_stat_label_part_is_its_label() {
    let mut s = Shown::new(&view(
        "",
        "<Stat value={3}><Label>Opened <Em>today</Em></Label></Stat>",
    ));
    assert_eq!(s.codes(), Vec::<String>::new());
    assert_eq!(s.lines(), ["Opened today", "3"]);
}

/// Given a badge and a button with style tags, when drawn, then neither label is selectable
/// text, each reports its plain text, and the button still runs its actions.
fn badge_and_button_labels_take_style_tags() {
    let mut s = Shown::new(&view(
        "n: 0",
        "<Text>Before</Text>\n<Badge tone=\"success\"><Strong>Paid</Strong> in full</Badge>\n<Button onClick={set(local.n, 1)}>Open <Mono>all</Mono></Button>",
    ));
    assert_eq!(s.codes(), Vec::<String>::new());
    assert_eq!(s.lines(), ["Before"]);
    assert_eq!(s.note("Badge").as_deref(), Some("Paid in full"));
    assert_eq!(s.note("Button").as_deref(), Some("Open all"));
    s.press_button(0);
    assert_eq!(s.local("n"), Value::Num(1.0));
}

/// Given the corpus view that uses every one of these places, when it streams in a few bytes
/// at a time with a frame after each, then nothing panics and it ends showing what it shows
/// whole.
fn the_rich_labels_view_streams_like_it_reads_whole() {
    let src = include_str!("../../../corpus/rich-labels.view");
    let shown = |s: &mut layout_support::Shown| {
        let pane = s.pane.clone();
        s.cx.update(|cx| {
            let p = pane.read(cx);
            p.runtime()
                .doc()
                .preorder()
                .into_iter()
                .filter_map(|id| p.shown(id).map(str::to_string))
                .collect::<Vec<_>>()
        })
    };
    let mut whole = layout_support::Shown::open(src, 720., 1200.);
    assert!(whole.codes().is_empty(), "{:?}", whole.codes());
    let mut s = layout_support::Shown::open("", 720., 1200.);
    let bytes: Vec<char> = src.chars().collect();
    for piece in bytes.chunks(7) {
        s.append(&piece.iter().collect::<String>());
    }
    assert_eq!(shown(&mut s), shown(&mut whole));
}

fn main() {
    runner::run(
        "inline_places",
        &[
            (
                "a_callout_is_selected_in_its_place_with_its_title",
                a_callout_is_selected_in_its_place_with_its_title,
            ),
            (
                "a_select_none_callout_is_left_out_of_the_selection",
                a_select_none_callout_is_left_out_of_the_selection,
            ),
            (
                "a_link_in_a_callout_runs_its_actions",
                a_link_in_a_callout_runs_its_actions,
            ),
            (
                "list_children_draw_each_item_with_its_item",
                list_children_draw_each_item_with_its_item,
            ),
            (
                "a_link_in_a_list_item_sees_its_item",
                a_link_in_a_list_item_sees_its_item,
            ),
            (
                "a_table_column_draws_inline_tags_per_row",
                a_table_column_draws_inline_tags_per_row,
            ),
            (
                "a_row_click_where_a_link_was_followed_still_runs",
                a_row_click_where_a_link_was_followed_still_runs,
            ),
            (
                "a_link_is_followed_with_another_linked_paragraph_below",
                a_link_is_followed_with_another_linked_paragraph_below,
            ),
            (
                "a_card_title_part_takes_the_place_of_title",
                a_card_title_part_takes_the_place_of_title,
            ),
            (
                "a_stat_label_part_is_its_label",
                a_stat_label_part_is_its_label,
            ),
            (
                "badge_and_button_labels_take_style_tags",
                badge_and_button_labels_take_style_tags,
            ),
            (
                "the_rich_labels_view_streams_like_it_reads_whole",
                the_rich_labels_view_streams_like_it_reads_whole,
            ),
        ],
    );
}
