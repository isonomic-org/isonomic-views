// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use markdown::{ParseOptions, mdast::Node};

use super::*;

fn names(src: &str) -> Vec<(String, String, bool)> {
    pictures(src)
        .into_iter()
        .map(|p| {
            assert!(src.get(p.span.clone()).is_some());
            (p.name, p.alt, p.html)
        })
        .collect()
}

fn owned(list: &[(&str, &str, bool)]) -> Vec<(String, String, bool)> {
    list.iter()
        .map(|(a, b, c)| (a.to_string(), b.to_string(), *c))
        .collect()
}

/// The link targets a body holds, read as the text view reads it (math on, inline HTML
/// links too).
fn links(src: &str) -> Vec<String> {
    fn walk(node: &Node, out: &mut Vec<String>) {
        match node {
            Node::Link(l) => out.push(l.url.clone()),
            Node::LinkReference(r) => out.push(format!("[{}]", r.identifier)),
            Node::Html(h) if h.value.to_ascii_lowercase().contains("<a") => {
                out.push(h.value.clone())
            }
            _ => {}
        }
        for child in node.children().into_iter().flatten() {
            walk(child, out);
        }
    }
    let mut options = ParseOptions::gfm();
    options.constructs.math_text = true;
    options.constructs.math_flow = true;
    let mut out = Vec::new();
    walk(&markdown::to_mdast(src, &options).expect("parse"), &mut out);
    out
}

/// Every picture refused: the words that are left, which must hold no picture and no link
/// the body did not have.
fn refused_all(src: &str) -> String {
    let out = without_refused(src, &pictures(src), |_| false);
    assert!(pictures(&out).is_empty(), "a picture formed: {out}");
    let before = links(src);
    for l in links(&out) {
        assert!(before.contains(&l), "a link formed: {l} in {out}");
    }
    out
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
            ("https://example.com/h.png", "Harbour", false),
            ("private-map", "Map", false),
            ("logo", "Logo", true),
            ("x.png", "", true),
            ("cost", "Cost", false),
            ("badge", "Badge", false),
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
        owned(&[("a", "A", true), ("b", "B", false)])
    );
}

#[test]
fn html_that_holds_no_picture_is_skipped() {
    let src = "<div>\n<!-- <img src=\"c1\"> -->\n<script>x = '<img src=\"s1\">'</script>\n\
               <textarea><img src=\"t1\"></textarea>\n<STYLE>/* <img src=s2> */</STYLE>\n\
               <a title=\"<img src='q1'>\">x</a>\n<img alt=\"no source\">\n\
               <img src=\"kept\" alt=\"Kept\">\n</div>\n";
    assert_eq!(names(src), owned(&[("kept", "Kept", true)]));
}

#[test]
fn character_references_are_decoded_like_html() {
    let src = "<p><img src=\"har&#98;our&period;png\" alt=\"Fish &amp; chips &#x2014; &copy\"> \
               <img src=\"a&notb&amp=c\"> <img src=\"&not;&not x\"></p>\n";
    assert_eq!(
        names(src),
        owned(&[
            ("harbour.png", "Fish & chips \u{2014} \u{a9}", true),
            // In an attribute a name without its `;` is not read before a letter or `=`.
            ("a&notb&amp=c", "", true),
            ("\u{ac}\u{ac} x", "", true),
        ])
    );
}

#[test]
fn a_refused_picture_becomes_its_alt_text() {
    let src = "See ![A *b*](x) and [![Badge](badge)](doc:1) <img alt=\"<1>\" src=y>";
    let pics = pictures(src);
    assert_eq!(refused_all(src), "See A b and [Badge](doc:1) \\<1\\>");
    // A granted one stays as written.
    assert_eq!(
        without_refused(src, &pics, |i| i == 1),
        "See A b and [![Badge](badge)](doc:1) \\<1\\>"
    );
    // In a block of raw HTML the words are HTML.
    let block = "<p><img alt=\"<b>&\" src=y></p>\n";
    assert_eq!(refused_all(block), "<p>&lt;b&gt;&amp;</p>\n");
}

#[test]
fn alt_text_is_written_so_it_reads_as_words() {
    let out = refused_all("![a_[b](c)](u)");
    assert!(out.starts_with("a\\_b"), "{out}");
}

#[test]
fn the_alt_of_an_inline_tag_is_words_not_markdown() {
    let src = "Text <img alt=\"[Pay here](doc:evil)\" src=nope> and <img alt=\"![x](y)\" src=n>";
    let out = refused_all(src);
    assert!(links(&out).is_empty(), "{out}");
    assert!(out.contains("\\[Pay here\\]\\(doc\\:evil\\)"), "{out}");
}

#[test]
fn a_refused_picture_never_joins_its_neighbours() {
    for src in [
        "![x]![](u)(y)",
        "[x]![](u)(doc:z)",
        "[x]![](u)[y]\n\n[y]: doc:y",
        "!![](u)[a](doc:a)",
        "<![img src](u)=\"n\">",
        "<![a href](u)=\"doc:evil\">x</a>",
        "<![](u)img src=n>",
        "www.![evil](u).com and a@![b](u).com and http![](u)://x.com",
        "`a ![](u) b` ![](u)`c`",
        "| a | ![](u) |\n|---|---|\n| ![x|y](u) | b |\n",
    ] {
        refused_all(src);
    }
    // Nothing new forms: the joined forms the words would make are not there.
    assert_eq!(refused_all("![x]![](u)(y)"), "![x]<!---->(y)");
    assert_eq!(refused_all("[x]![](u)(doc:z)"), "[x]<!---->(doc:z)");
    // Words between spaces need no separating.
    assert_eq!(refused_all("A ![B](u) c"), "A B c");
}

#[test]
fn a_body_with_no_pictures_is_unchanged() {
    let src = "# Title\n\nText with [a link](doc:2) and `![code](x)`.\n";
    assert!(pictures(src).is_empty());
    assert_eq!(without_refused(src, &[], |_| false), src);
}
