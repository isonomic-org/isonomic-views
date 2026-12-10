// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests for the list as it is drawn: texts and records, the marker or the record's icon,
//! numbers, the empty text and items at their edges. Titles and descriptions are selectable
//! text; markers, icons and badges are not, so those are read from the picture.

mod cell_support;

mod runner;

use cell_support::{Rng, Shown, view};

fn list(items: &str, extra: &str) -> Shown {
    Shown::new(&view("", &format!("<List items={{{items}}}{extra} />")))
}

/// Given a list of three texts, when drawn, then the reader selects the three texts in order,
/// one per line, without the markers.
fn a_list_of_texts_draws_each_item() {
    let mut s = list(r#"["Bread", "Milk", "Eggs"]"#, "");
    assert_eq!(s.lines(), ["Bread", "Milk", "Eggs"]);
}

/// Given records with a title, a description and a badge, when drawn, then title and
/// description are selected in order and the badge is drawn at the right.
fn a_list_of_records_draws_title_description_and_badge() {
    let rec = |badge: &str| {
        list(
            &format!(r#"[{{title: "Ada", description: "Engineer", badge: "{badge}"}}]"#),
            "",
        )
    };
    let mut s = rec("New");
    assert_eq!(s.lines(), ["Ada", "Engineer"]);
    let (lo, _) = s.differs_from(&mut rec("")).expect("the badge is drawn");
    assert!(lo > 360., "the badge sits at the right, from {lo}");
}

/// The runs of columns, in logical pixels, where something is drawn on the line of `title`
/// left of the title's text: the marker and the icon. Read before any selection is left on.
fn marks(s: &mut Shown, title: &str) -> Vec<(f32, f32)> {
    let top = s.find_y(title).expect("the title is drawn");
    let mut bottom = top;
    // Only the title's own line: never down to the next block's text.
    while bottom < top + 30. && s.line_at(bottom + 1.).trim_end() == title {
        bottom += 1.;
    }
    let (px, scale, width) = s.pixels();
    let text_left = s.left_of(top, title).expect("the title is selectable");
    let rows = px.len() / width;
    // Stop short of the title's first glyph, which is drawn a few pixels left of where its
    // selection starts; the marker column ends a whole gap (12 pixels) before the title.
    let end = ((text_left - 5.) * scale) as usize;
    let (r0, r1) = (
        ((top - 1.) * scale) as usize,
        ((bottom + 1.) * scale) as usize,
    );
    // The page behind the item: the window's left edge on the same pixel row.
    let band = |c: usize| (r0..r1.min(rows)).any(|r| px[r * width + c] != px[r * width]);
    let mut runs = Vec::new();
    let mut open: Option<usize> = None;
    for c in 1..=end {
        match (band(c) && c < end, open) {
            (true, None) => open = Some(c),
            (false, Some(a)) => {
                runs.push((a as f32 / scale, c as f32 / scale));
                open = None;
            }
            _ => {}
        }
    }
    runs
}

/// Given a record with an `icon` from the icon list, when drawn, then the icon is drawn in
/// the bullet's place: one mark left of the title, starting where the bullet starts, and no
/// bullet beside it. The title reads as before.
fn a_record_icon_takes_the_marker_s_place() {
    let mut with = list(r#"[{title: "Ada", icon: "star"}]"#, "");
    let mut without = list(r#"[{title: "Ada"}]"#, "");
    assert_ne!(with.picture(), without.picture(), "the icon is not drawn");
    let bullet = marks(&mut without, "Ada");
    let icon = marks(&mut with, "Ada");
    assert_eq!(bullet.len(), 1, "one bullet: {bullet:?}");
    assert_eq!(
        icon.len(),
        1,
        "the icon alone, no bullet beside it: {icon:?}"
    );
    assert!(
        (icon[0].0 - bullet[0].0).abs() < 4.,
        "the icon starts where the bullet does: {icon:?} {bullet:?}"
    );
    assert!(
        icon[0].1 - icon[0].0 > bullet[0].1 - bullet[0].0,
        "{icon:?} {bullet:?}"
    );
    assert_eq!(with.lines(), ["Ada"]);
}

/// Given two icons, when drawn, then each is drawn as itself: the pictures differ.
fn each_icon_name_draws_its_own_icon() {
    let a = list(r#"[{title: "Ada", icon: "star"}]"#, "").picture();
    let b = list(r#"[{title: "Ada", icon: "bell"}]"#, "").picture();
    assert_ne!(a, b);
}

/// Given a record whose `icon` is not in the icon list, or is not text, when drawn, then the
/// item keeps its bullet and draws as the record without an icon.
fn an_unknown_icon_keeps_the_bullet() {
    let plain = list(r#"[{title: "Ada"}]"#, "").picture();
    for icon in [r#""no-such-icon""#, "null", "3", r#""""#] {
        let p = list(&format!(r#"[{{title: "Ada", icon: {icon}}}]"#), "").picture();
        assert_eq!(p, plain, "icon={icon}");
    }
}

/// Given an ordered list whose record has an icon, when drawn, then the number is drawn as
/// without the icon and the icon follows it: the marks left of the title are the number's,
/// unmoved, and then one more that starts after the number ends. Only the title selects.
fn a_numbered_item_keeps_its_number_beside_its_icon() {
    let mut with = list(r#"[{title: "Ada", icon: "star"}]"#, " ordered");
    let mut without = list(r#"[{title: "Ada"}]"#, " ordered");
    let number = marks(&mut without, "Ada");
    let both = marks(&mut with, "Ada");
    assert!(!number.is_empty(), "the number is drawn");
    assert_eq!(both.len(), number.len() + 1, "{both:?} {number:?}");
    assert_eq!(
        &both[..number.len()],
        &number[..],
        "the number stays where it was"
    );
    let ends = number.last().map_or(0., |r| r.1);
    assert!(
        both[number.len()].0 > ends,
        "the icon starts after the number: {both:?}"
    );
    assert_eq!(with.lines(), ["Ada"]);
}

/// Given a record with a description and no title, when drawn, then the description is the
/// only text of the item: no empty title line is selected before it.
fn a_record_without_a_title_shows_its_description_alone() {
    let mut s = list(
        r#"[{description: "Engineer"}, {title: "Lin", description: "Designer"}]"#,
        "",
    );
    assert_eq!(s.lines(), ["Engineer", "Lin", "Designer"]);
}

/// Given text items and records mixed, and a number item, when drawn, then each draws by its
/// own shape and the number as its text.
fn mixed_items_draw_each_by_its_shape() {
    let mut s = list(r#"["Bread", {title: "Milk", badge: "2"}, 7]"#, "");
    assert_eq!(s.lines(), ["Bread", "Milk", "7"]);
}

/// Given `items` that is null, a record, or a number, when drawn, then each is an empty list
/// with its empty text.
fn items_that_are_not_a_list_are_empty() {
    let empty = list("[]", "").picture();
    for items in ["null", "{title: \"x\"}", "3"] {
        assert_eq!(list(items, "").picture(), empty, "items={items}");
    }
}

/// Given `items={[]}` with and without `empty`, when drawn, then no item text is selectable,
/// the default is "Nothing here yet." and another text draws differently.
fn the_empty_text_is_shown_when_there_are_no_items() {
    let mut s = list("[]", r#" empty="No notes yet.""#);
    assert_eq!(s.text(), "");
    let default = list("[]", "").picture();
    let written = list("[]", r#" empty="Nothing here yet.""#).picture();
    assert_eq!(default, written);
    assert_ne!(s.picture(), default);
}

/// Given 30 lists of random items (seed 5): texts, numbers, nulls, records with some of
/// title, description, badge and icon, when drawn, then nothing panics, every title and
/// description written as text is selectable, and each record with an icon outside the icon
/// set gives one `bad-value` warning, and nothing else is reported.
fn random_items_never_break_the_list() {
    let mut rng = Rng(5);
    let icons = ["star", "bell", "nope", "trophy"];
    for _ in 0..30 {
        let n = rng.below(6) as usize;
        let mut items = Vec::new();
        let mut want = Vec::new();
        let mut unknown = 0;
        for i in 0..n {
            match rng.below(4) {
                0 => {
                    items.push(format!("\"t{i}\""));
                    want.push(format!("t{i}"));
                }
                1 => {
                    items.push(format!("{i}"));
                    want.push(format!("{i}"));
                }
                _ => {
                    let mut f = vec![format!("title: \"r{i}\"")];
                    want.push(format!("r{i}"));
                    if rng.below(2) == 0 {
                        f.push(format!("description: \"d{i}\""));
                        want.push(format!("d{i}"));
                    }
                    if rng.below(2) == 0 {
                        f.push(format!("badge: \"b{i}\""));
                    }
                    if rng.below(2) == 0 {
                        let icon = icons[rng.below(4) as usize];
                        unknown += usize::from(icon == "nope");
                        f.push(format!("icon: \"{icon}\""));
                    }
                    items.push(format!("{{{}}}", f.join(", ")));
                }
            }
        }
        let src = format!("[{}]", items.join(", "));
        let mut s = list(&src, "");
        assert_eq!(s.lines(), want, "items={src}");
        assert_eq!(s.codes(), vec!["bad-value"; unknown], "items={src}");
    }
}

/// Given the corpus view campaign-results.view, when it is drawn, then the table with default
/// columns is headed by the first row's fields, the percent and date columns read as written
/// below, the list's records read title then description, and the view has no diagnostics.
fn the_campaign_results_view_matches_its_golden_text() {
    let src = include_str!("../../../corpus/campaign-results.view");
    let src = src.replace("</View>", &format!("{}\n</View>", cell_support::END));
    let mut s = Shown::new(&src);
    let text = s.text();
    for golden in [
        "channel\nvisits\nEmail\n4200\nSearch\n3100\nSocial\n1800",
        "Send\nDate\nOpened\nClicked\nWelcome\nMar 2, 2027\n48%\n6%\nReminder\nMar 9, 2027\n\
         36%\n2%\nLast call\nMar 16, 2027\n30%\n2%",
        "Short subject lines won\nUnder six words opened best.\nSearch brought steady visits\n\
         Last call came too late\nMost readers had already bought.",
    ] {
        assert!(text.contains(golden), "{golden:?} not in {text:?}");
    }
    assert_eq!(s.codes(), Vec::<String>::new());
}

fn main() {
    runner::run(
        "list_items",
        &[
            (
                "a_list_of_texts_draws_each_item",
                a_list_of_texts_draws_each_item,
            ),
            (
                "a_list_of_records_draws_title_description_and_badge",
                a_list_of_records_draws_title_description_and_badge,
            ),
            (
                "a_record_icon_takes_the_marker_s_place",
                a_record_icon_takes_the_marker_s_place,
            ),
            (
                "each_icon_name_draws_its_own_icon",
                each_icon_name_draws_its_own_icon,
            ),
            (
                "an_unknown_icon_keeps_the_bullet",
                an_unknown_icon_keeps_the_bullet,
            ),
            (
                "a_numbered_item_keeps_its_number_beside_its_icon",
                a_numbered_item_keeps_its_number_beside_its_icon,
            ),
            (
                "a_record_without_a_title_shows_its_description_alone",
                a_record_without_a_title_shows_its_description_alone,
            ),
            (
                "mixed_items_draw_each_by_its_shape",
                mixed_items_draw_each_by_its_shape,
            ),
            (
                "items_that_are_not_a_list_are_empty",
                items_that_are_not_a_list_are_empty,
            ),
            (
                "the_empty_text_is_shown_when_there_are_no_items",
                the_empty_text_is_shown_when_there_are_no_items,
            ),
            (
                "random_items_never_break_the_list",
                random_items_never_break_the_list,
            ),
            (
                "the_campaign_results_view_matches_its_golden_text",
                the_campaign_results_view_matches_its_golden_text,
            ),
        ],
    );
}
