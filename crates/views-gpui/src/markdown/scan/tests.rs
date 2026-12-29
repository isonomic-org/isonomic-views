// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn names(src: &str) -> Vec<String> {
    pictures(src)
        .0
        .into_iter()
        .map(|p| {
            assert!(src.get(p.span.clone()).is_some());
            p.name
        })
        .collect()
}

fn text(src: &str) -> String {
    html_as_text(src).expect("no HTML left")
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
    assert!(names(&text(src)).is_empty());
}

#[test]
fn a_body_with_no_pictures_names_none() {
    let src = "# Title\n\nText with [a link](doc:2) and `![code](x)`.\n";
    assert!(pictures(src).0.is_empty());
}

#[test]
fn code_blocks_are_found_in_order() {
    let src = "```\na\n```\n\n> ```rust\n> b\n> ```\n\n    indented\n";
    let (_, fences) = pictures(src);
    assert_eq!(fences.len(), 3);
    assert!(fences.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn html_in_a_sentence_is_escaped_into_text_and_code_is_left_alone() {
    assert_eq!(text("<b>x</b> y"), "\\<b\\>x\\<\\/b\\> y");
    assert_eq!(
        text("Pay $5 <i>now</i> or $10"),
        "Pay $5 \\<i\\>now\\<\\/i\\> or $10"
    );
    let code = "`<b>` and\n\n```\n<script>x()</script>\n```\n";
    assert_eq!(text(code), code);
    let link = "<https://example.com> and a < b";
    assert_eq!(text(link), link);
    assert_eq!(text("no tags at all"), "no tags at all");
}

#[test]
fn a_block_of_html_is_left_as_written() {
    for src in [
        "<div>\n<p>a &amp; b \\ c</p>\n</div>\n",
        "<div>\n# Title\n</div>\n",
        "<div>\n```\ncode\n```\n</div>\n",
        "<pre>\n![x](name)\n\n</pre>\n",
        "<div title=\"$a$\">\n- item\n</div>\n",
        "> <div>\n> # Quoted\n> </div>\n",
    ] {
        assert_eq!(text(src), src);
        assert!(names(src).is_empty(), "{src:?}");
    }
}

#[test]
fn escaping_twice_changes_nothing_more() {
    for src in ["<b>x</b>", "<div>\n\\<b>y</b>\n</div>\n", "a <!-- c --> b"] {
        let once = text(src);
        assert!(html_spans(&once).is_empty(), "{src:?} gave {once:?}");
        assert_eq!(text(&once), once);
    }
}

#[test]
fn a_tag_hidden_behind_backticks_is_still_text() {
    // Each tag's attribute holds a backtick that pairs with one outside it.
    let src = "<s x=\"`\">`<s x=\"`\">`<s x=\"`\">`<s x=\"`\">`<b x=\"``\">bold</b>`";
    // Either every tag is text, or the body is not read as Markdown at all.
    if let Some(out) = html_as_text(src) {
        assert!(html_spans(&out).is_empty(), "{out:?}");
    }
    let paired = "<b x=\"`\">bold</b> and `code`";
    assert!(html_spans(&text(paired)).is_empty());
}

#[test]
fn html_left_after_every_pass_gives_up_on_markdown() {
    assert_eq!(escaped("<b>x</b>", 0), None);
    assert_eq!(
        escaped("<b>x</b>", 1).as_deref(),
        Some("\\<b\\>x\\<\\/b\\>")
    );
    assert_eq!(escaped("plain", 0).as_deref(), Some("plain"));
}
