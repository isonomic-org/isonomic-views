// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn names(src: &str) -> Vec<(String, bool)> {
    pictures(src)
        .into_iter()
        .map(|p| {
            assert!(src.get(p.span.clone()).is_some());
            (p.name, p.html)
        })
        .collect()
}

fn owned(list: &[(&str, bool)]) -> Vec<(String, bool)> {
    list.iter().map(|(a, b)| (a.to_string(), *b)).collect()
}

#[test]
fn every_kind_of_picture_is_found() {
    let src = "A ![Harbour](https://example.com/h.png) and ![Map][m].\n\n\
               [m]: private-map\n\n\
               <p><IMG alt=\"Logo\" src='logo'></p>\n\n\
               Inline <img src=x.png> and $5 ![Cost](cost) $10.\n\n\
               [![Badge](badge)](doc:1) `![code](no)`\n";
    assert_eq!(
        names(src),
        owned(&[
            ("https://example.com/h.png", false),
            ("private-map", false),
            ("logo", true),
            ("x.png", true),
            ("cost", false),
            ("badge", false),
        ])
    );
}

#[test]
fn math_is_read_as_the_text_view_reads_it() {
    // A display formula is drawn as code: nothing in it is a picture.
    assert!(names("$$\n![a](inside)\n$$\n").is_empty());
    // Prose between two dollar signs is prose again, an inline tag included.
    assert_eq!(
        names("Pay $5 <img src=\"a\" alt=\"A\"> or $10 ![B](b) today."),
        owned(&[("a", true), ("b", false)])
    );
}

#[test]
fn html_that_holds_no_picture_is_skipped() {
    let src = "<div>\n<!-- <img src=\"c1\"> -->\n<script>x = '<img src=\"s1\">'</script>\n\
               <textarea><img src=\"t1\"></textarea>\n<STYLE>/* <img src=s2> */</STYLE>\n\
               <a title=\"<img src='q1'>\">x</a>\n<img alt=\"no source\">\n\
               <img src=\"kept\" alt=\"Kept\">\n</div>\n";
    assert_eq!(names(src), owned(&[("kept", true)]));
}

#[test]
fn character_references_are_decoded_like_html() {
    let src = "<p><img src=\"har&#98;our&period;png\" alt=\"Fish &amp; chips &#x2014; &copy\"> \
               <img src=\"a&notb&amp=c\"> <img src=\"&not;&not x\"></p>\n";
    assert_eq!(
        names(src),
        owned(&[
            ("harbour.png", true),
            // In an attribute a name without its `;` is not read before a letter or `=`.
            ("a&notb&amp=c", true),
            ("\u{ac}\u{ac} x", true),
        ])
    );
}

#[test]
fn a_body_with_no_pictures_names_none() {
    let src = "# Title\n\nText with [a link](doc:2) and `![code](x)`.\n";
    assert!(pictures(src).is_empty());
}
