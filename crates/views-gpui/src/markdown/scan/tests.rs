// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn names(src: &str) -> Vec<String> {
    pictures(src)
        .into_iter()
        .map(|p| {
            assert!(src.get(p.span.clone()).is_some());
            p.name
        })
        .collect()
}

#[test]
fn every_kind_of_picture_is_found() {
    let src = "A ![Harbour](https://example.com/h.png) and ![Map][m].\n\n\
               [m]: private-map\n\n\
               Inline and $5 ![Cost](cost) $10.\n\n\
               [![Badge](badge)](doc:1) `![code](no)`\n";
    assert_eq!(
        names(src),
        ["https://example.com/h.png", "private-map", "cost", "badge"]
    );
}

#[test]
fn math_is_read_as_the_text_view_reads_it() {
    // A display formula is drawn as code: nothing in it is a picture.
    assert!(names("$$\n![a](inside)\n$$\n").is_empty());
    // Prose between two dollar signs is prose again.
    assert_eq!(names("Pay $5 *now* or $10 ![B](b) today."), ["b"]);
}

#[test]
fn html_is_text_and_names_no_picture() {
    let src = "<p><IMG alt=\"Logo\" src='logo'></p>\n\nInline <img src=x.png> here.\n";
    assert!(names(src).is_empty());
}

#[test]
fn a_body_with_no_pictures_names_none() {
    let src = "# Title\n\nText with [a link](doc:2) and `![code](x)`.\n";
    assert!(pictures(src).is_empty());
}

#[test]
fn html_is_escaped_into_text_and_code_is_left_alone() {
    assert_eq!(html_as_text("<b>x</b> y"), "\\<b>x\\</b> y");
    assert_eq!(
        html_as_text("<div>\n<p>a &amp; b \\ c</p>\n</div>\n"),
        "\\<div>\n\\<p>a \\&amp; b \\\\ c\\</p>\n\\</div>\n"
    );
    assert_eq!(
        html_as_text("Pay $5 <i>now</i> or $10"),
        "Pay $5 \\<i>now\\</i> or $10"
    );
    let code = "`<b>` and\n\n```\n<script>x()</script>\n```\n";
    assert_eq!(html_as_text(code), code);
    let link = "<https://example.com> and a < b";
    assert_eq!(html_as_text(link), link);
}

#[test]
fn escaping_twice_changes_nothing_more() {
    for src in ["<b>x</b>", "<div>\n\\<b>y</b>\n</div>\n", "a <!-- c --> b"] {
        let once = html_as_text(src);
        assert!(html_spans(&once).is_empty(), "{src:?} gave {once:?}");
        assert_eq!(html_as_text(&once), once);
    }
}
