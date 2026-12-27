// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Scroll areas that scroll sideways, grow to a `max-h-*` cap and then scroll, and keep a
//! `Sticky` first child in place. Buttons serve as markers.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

#[path = "layout_support/mod.rs"]
mod layout_support;

use layout_support::{Shown, check_codes, f, near, run};

fn rows(n: usize) -> String {
    (0..n)
        .map(|i| format!("<Button>row {i}</Button>"))
        .collect()
}

const WIDE_SRC: &str = r#"<View version="0.1"><ScrollArea direction="horizontal" height="xs"><Row class="shrink-0">ROWS</Row></ScrollArea></View>"#;

/// Given `ScrollArea direction="horizontal"` and
/// `direction="both"`, when the view is checked, then there is no diagnostic.
fn scroll_direction_validates() {
    for d in ["horizontal", "both"] {
        let src = format!(
            r#"<View version="0.1"><ScrollArea direction="{d}"><Text>x</Text></ScrollArea></View>"#
        );
        let codes = check_codes(&src);
        assert!(codes.is_empty(), "{d}: {codes:?}");
    }
}

/// Given a horizontal scroll area holding a row of 40 buttons wider
/// than the 600 px window, when it is drawn and the wheel turns sideways far past the end,
/// then at first the last button is clipped and the first shows, and afterwards the last
/// button shows and the first is clipped.
fn a_wide_row_scrolls_sideways() {
    let mut s = Shown::open(&WIDE_SRC.replace("ROWS", &rows(40)), 600., 600.);
    assert!(s.visible("Button", 0), "the first button at first");
    assert!(
        !s.visible("Button", 39),
        "the last button is out of sight at first"
    );
    let over = s.eid("Button", 0);
    s.wheel(over, -10000., 0.);
    assert!(s.visible("Button", 39), "the last button after the turn");
    assert!(!s.visible("Button", 0), "the first button scrolled away");
}

/// Given the classes `max-h-24` and `max-h-96`, when they are
/// parsed, then neither is a bad word; `max-h-17` (not a size step) is.
fn max_h_classes_parse_from_the_size_steps() {
    let (_, bad) = views_catalog::parse_class("max-h-24 max-h-96 max-h-17");
    assert_eq!(bad, ["max-h-17"]);
}

/// The drawn height of the first scroll area: from its first row to the button after it.
fn capped_height(n: usize) -> f32 {
    let src = format!(
        r#"<View version="0.1"><ScrollArea class="max-h-24">{}</ScrollArea><Button>after</Button></View>"#,
        rows(n)
    );
    let mut s = Shown::open(&src, 600., 900.);
    let codes = s.codes();
    assert!(codes.is_empty(), "{codes:?}");
    let first = s.bounds("Button", 0);
    let after = s.bounds("Button", n);
    // The view's gap is 12 px (`gap-3`).
    f(after.origin.y - first.origin.y) - 12.
}

/// Given a `ScrollArea class="max-h-24"`, when it holds one row and
/// when it holds 30, then with one row it is only as tall as the row (under 96 px), and with
/// 30 it stops at 96 px.
fn max_h_grows_to_the_cap_then_scrolls() {
    let one = capped_height(1);
    assert!(one < 90., "one row: {one}");
    let many = capped_height(30);
    assert!((many - 96.).abs() <= 1., "30 rows: {many}");
}

/// Given a `Col`, a `Card`, a `Row` and a `Grid` each with `max-h-24` and 30 buttons, when
/// drawn, then each stops at 96 px with its last button out of sight, and after the wheel
/// turns over it far past the end, its last button shows: a capped container scrolls.
fn a_capped_container_scrolls() {
    for (open, close) in [
        ("<Col class=\"max-h-24\">", "</Col>"),
        ("<Card class=\"max-h-24\">", "</Card>"),
        ("<Row wrap class=\"max-h-24\">", "</Row>"),
        ("<Grid cols={1} class=\"max-h-24\">", "</Grid>"),
    ] {
        let src = format!(
            r#"<View version="0.1">{open}{}{close}<Button>after</Button></View>"#,
            rows(30)
        );
        let mut s = Shown::open(&src, 600., 900.);
        let codes = s.codes();
        assert!(codes.is_empty(), "{open}: {codes:?}");
        let (first, after) = (s.bounds("Button", 0), s.bounds("Button", 30));
        let h = f(after.origin.y - first.origin.y) - 12.;
        assert!(h <= 97., "{open}: {h} px, not capped at 96");
        assert!(
            !s.visible("Button", 29),
            "{open}: the last row is hidden at first"
        );
        let over = s.eid("Button", 0);
        s.wheel(over, 0., -5000.);
        assert!(
            s.visible("Button", 29),
            "{open}: the last row shows after the turn"
        );
        assert!(s.visible("Button", 30), "{open}: the button after stays");
    }
}

/// Given a `Col class="max-h-12"` with 10 rows inside a `Col` or a `ScrollArea` with
/// `max-h-24` and 20 more rows, when the wheel turns over the inner one far past its end,
/// then the outer one moves too: its last row shows.
fn a_capped_container_inside_another_hands_the_wheel_on() {
    for (open, close) in [
        ("<Col class=\"max-h-24\">", "</Col>"),
        ("<ScrollArea class=\"max-h-24\">", "</ScrollArea>"),
    ] {
        let src = format!(
            r#"<View version="0.1">{open}<Col class="max-h-12">{}</Col>{}{close}</View>"#,
            rows(10),
            rows(20)
        );
        let mut s = Shown::open(&src, 600., 900.);
        let codes = s.codes();
        assert!(codes.is_empty(), "{open}: {codes:?}");
        assert!(
            !s.visible("Button", 29),
            "{open}: the outer end is hidden at first"
        );
        let over = s.eid("Button", 0);
        s.wheel(over, 0., -5000.);
        assert!(
            s.visible("Button", 29),
            "{open}: the outer end shows after the turn"
        );
    }
}

/// Given a `Col class="max-h-24"` of 30 rows turned down a little by the wheel, when the
/// view draws again after a state change elsewhere, then the rows stay where the wheel left
/// them: the scroll offset is kept.
fn a_capped_container_keeps_its_offset_when_drawn_again() {
    let src = format!(
        r#"<View version="0.1" local={{{{ n: 0 }}}}><Col class="max-h-24">{}</Col><Button onClick={{set(local.n, local.n + 1)}}>again</Button><Text>{{local.n}}</Text></View>"#,
        rows(30)
    );
    let mut s = Shown::open(&src, 600., 900.);
    let top = s.bounds("Button", 0).origin.y;
    let over = s.eid("Button", 0);
    s.wheel(over, 0., -40.);
    let turned = s.bounds("Button", 0).origin.y;
    assert!(
        f(top - turned) > 10.,
        "the wheel moved the rows: {top:?} to {turned:?}"
    );
    let again = s.eid("Button", 30);
    s.click(again);
    assert_eq!(s.get(&["local", "n"]), views_expr::Value::Num(1.0));
    let after = s.bounds("Button", 0).origin.y;
    assert!(near(after, turned), "kept: {turned:?}, now {after:?}");
}

/// Given a `Row` of two `Card class="max-h-64"`, each with a line of text far wider than
/// half the 600 px window and a button, when drawn, then the cards share the row: the
/// second card's button starts in the right half of the window, ends inside it and shows.
fn capped_cards_in_a_row_share_its_width() {
    let words = "wide ".repeat(20);
    let card = format!(r#"<Card class="max-h-64"><Text>{words}</Text><Button>in</Button></Card>"#);
    let src = format!(r#"<View version="0.1"><Row>{card}{card}</Row></View>"#);
    let mut s = Shown::open(&src, 600., 900.);
    let codes = s.codes();
    assert!(codes.is_empty(), "{codes:?}");
    let b = s.bounds("Button", 1);
    let (start, end) = (f(b.origin.x), f(b.origin.x + b.size.width));
    assert!(
        (300. ..=600.).contains(&start) && end <= 600.,
        "the second button spans {start} to {end}, not in the right half"
    );
    assert!(s.visible("Button", 1), "the second card's button shows");
}

const STICKY: &str = r#"<View version="0.1"><ScrollArea height="sm"><Sticky><Button>head</Button></Sticky>ROWS</ScrollArea></View>"#;

/// Given a `ScrollArea` whose first child is a `Sticky`, when the
/// view is checked, then there is no diagnostic.
fn a_sticky_first_child_validates() {
    let codes = check_codes(&STICKY.replace("ROWS", &rows(3)));
    assert!(codes.is_empty(), "{codes:?}");
}

/// Given a 160 px scroll area with a `Sticky` header and 30 rows,
/// when the wheel turns far past the end, then the header is still visible at the same
/// place and the last row is visible too.
fn the_sticky_header_stays_while_the_rows_scroll() {
    let mut s = Shown::open(&STICKY.replace("ROWS", &rows(30)), 600., 900.);
    let head0 = s.bounds("Button", 0);
    let over = s.eid("Button", 1);
    s.wheel(over, 0., -5000.);
    assert!(s.visible("Button", 0), "the header still shows");
    assert!(
        near(s.bounds("Button", 0).origin.y, head0.origin.y),
        "in place"
    );
    assert!(s.visible("Button", 30), "the last row shows");
}

/// Given two `Sticky` children, and a `Sticky` that is not the first
/// child, when each view is checked, then each is reported once as `invalid-child`, and no
/// tag is unknown.
fn only_one_sticky_and_only_first() {
    let two = check_codes(&STICKY.replace("ROWS", "<Sticky><Text>again</Text></Sticky>"));
    let late = check_codes(
        r#"<View version="0.1"><ScrollArea><Text>a</Text><Sticky><Text>h</Text></Sticky></ScrollArea></View>"#,
    );
    for codes in [two, late] {
        assert_eq!(
            codes.iter().filter(|c| *c == "invalid-child").count(),
            1,
            "{codes:?}"
        );
        assert!(
            !codes.contains(&"unknown-component".to_string()),
            "{codes:?}"
        );
    }
}

/// Given a view of 40 buttons in a window 400 px tall, when it is
/// drawn and the wheel turns down far past the end, then at first the last button is out
/// of sight, and afterwards it shows and the first has scrolled away: the pane scrolls.
fn a_view_taller_than_its_pane_scrolls() {
    let src = format!(r#"<View version="0.1">{}</View>"#, rows(40));
    let mut s = Shown::open(&src, 600., 400.);
    assert!(s.visible("Button", 0), "the first button at first");
    assert!(
        !s.visible("Button", 39),
        "the last button is below at first"
    );
    let over = s.eid("Button", 0);
    s.wheel(over, 0., -10000.);
    assert!(s.visible("Button", 39), "the last button after the turn");
    assert!(!s.visible("Button", 0), "the first button scrolled away");
}

/// Given a button that runs `scrollTo('last')` above a short `ScrollArea` of 30 rows whose
/// last row has the key `last`, when the button is pressed, then the last row, out of sight
/// before, shows, and the area moved.
fn scroll_to_brings_an_element_in_an_area_into_sight() {
    let src = format!(
        r#"<View version="0.1"><Button onClick={{scrollTo('last')}}>go</Button><ScrollArea height="xs">{}<Button key="last">last</Button></ScrollArea></View>"#,
        rows(30)
    );
    let mut s = Shown::open(&src, 600., 600.);
    assert!(
        !s.visible("Button", 31),
        "the last row is out of sight at first"
    );
    let go = s.eid("Button", 0);
    s.click(go);
    s.frames();
    assert!(s.visible("Button", 31), "the last row after the press");
    let moved = s.cx.update(|cx| s.pane.read(cx).scroll_offsets());
    assert!(moved.iter().any(|y| *y < 0.), "an area moved: {moved:?}");
}

/// Given a view taller than its pane whose first button runs `focus('end')`, when it is
/// pressed, then the button with the key `end` at the bottom shows: the pane scrolled.
fn focus_scrolls_the_pane_to_its_target() {
    let src = format!(
        r#"<View version="0.1"><Button onClick={{focus('end')}}>go</Button>{}<Button key="end">end</Button></View>"#,
        rows(40)
    );
    let mut s = Shown::open(&src, 600., 400.);
    assert!(!s.visible("Button", 41), "the target is below at first");
    let go = s.eid("Button", 0);
    s.click(go);
    s.frames();
    assert!(s.visible("Button", 41), "the target after the press");
}

fn main() {
    run(
        "lay-scroll-wanted",
        &[
            ("scroll_direction_validates", scroll_direction_validates),
            ("a_wide_row_scrolls_sideways", a_wide_row_scrolls_sideways),
            (
                "max_h_classes_parse_from_the_size_steps",
                max_h_classes_parse_from_the_size_steps,
            ),
            (
                "max_h_grows_to_the_cap_then_scrolls",
                max_h_grows_to_the_cap_then_scrolls,
            ),
            ("a_capped_container_scrolls", a_capped_container_scrolls),
            (
                "a_capped_container_inside_another_hands_the_wheel_on",
                a_capped_container_inside_another_hands_the_wheel_on,
            ),
            (
                "capped_cards_in_a_row_share_its_width",
                capped_cards_in_a_row_share_its_width,
            ),
            (
                "a_capped_container_keeps_its_offset_when_drawn_again",
                a_capped_container_keeps_its_offset_when_drawn_again,
            ),
            (
                "a_sticky_first_child_validates",
                a_sticky_first_child_validates,
            ),
            (
                "the_sticky_header_stays_while_the_rows_scroll",
                the_sticky_header_stays_while_the_rows_scroll,
            ),
            (
                "only_one_sticky_and_only_first",
                only_one_sticky_and_only_first,
            ),
            (
                "a_view_taller_than_its_pane_scrolls",
                a_view_taller_than_its_pane_scrolls,
            ),
            (
                "scroll_to_brings_an_element_in_an_area_into_sight",
                scroll_to_brings_an_element_in_an_area_into_sight,
            ),
            (
                "focus_scrolls_the_pane_to_its_target",
                focus_scrolls_the_pane_to_its_target,
            ),
        ],
    );
}
