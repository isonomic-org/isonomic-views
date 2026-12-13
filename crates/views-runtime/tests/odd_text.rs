// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Odd text and odd inline content as the runtime builds it: empty text, a null expression
//! between words, an empty `Strong`, an empty expression between styled runs, two links
//! that touch, and a heading past the text limit.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Run, Runtime};

fn rt(src: &str) -> Runtime {
    let limits = Limits::default();
    Runtime::new(
        Doc::parse(src, &limits),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        limits,
    )
}

fn find(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(nth)
        .expect("node")
}

fn text(src: &str, tag: &str, nth: usize) -> String {
    let r = rt(src);
    r.text(find(&r, tag, nth), &Frame::root())
}

fn view(body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ e: \"\", none: null }}}}>\n  {body}\n</View>")
}

/// Each run as its text and whether it is bold.
fn shape(runs: &[Run]) -> Vec<(String, bool)> {
    runs.iter()
        .map(|r| (r.text.clone(), r.style.strong))
        .collect()
}

/// A `Text` whose only expression is null, an empty `Heading` and a `Text` of spaces are
/// empty; words around a null expression keep one space between them, not two.
#[test]
fn null_and_empty_text_leave_nothing_and_no_double_space() {
    let src = view(
        "<Text>{local.none}</Text>\n  <Heading></Heading>\n  <Text>   </Text>\n  <Text>Total: {local.none} items</Text>",
    );
    assert_eq!(text(&src, "Text", 0), "");
    assert_eq!(text(&src, "Heading", 0), "");
    assert_eq!(text(&src, "Text", 1), "");
    assert_eq!(text(&src, "Text", 2), "Total: items");
}

/// A heading longer than the text limit, of two-byte and four-byte characters, is cut at
/// the limit on a character boundary.
#[test]
fn a_heading_past_the_text_limit_is_cut_on_a_character_boundary() {
    let limit = Limits::default().max_text;
    for unit in ["é", "😀", "e\u{301}"] {
        let body = unit.repeat(limit / unit.len() + 7);
        let t = text(&view(&format!("<Heading>{body}</Heading>")), "Heading", 0);
        assert!(
            t.len() <= limit && t.len() + 4 > limit,
            "{unit}: {}",
            t.len()
        );
        assert!(body.starts_with(&t), "{unit}: the cut text is a prefix");
    }
}

/// An empty `Strong` between two words leaves one space between them.
#[test]
fn an_empty_strong_between_words_leaves_one_space() {
    assert_eq!(
        text(&view("<Text>a <Strong></Strong> b</Text>"), "Text", 0),
        "a b"
    );
}

/// An expression that gives no text, with spaces on both sides, between two bold words
/// leaves one plain space between them.
#[test]
fn an_empty_expression_between_styled_runs_leaves_one_space() {
    let r = rt(&view(
        "<Text><Strong>a</Strong> {local.e} <Strong>b</Strong></Text>",
    ));
    let runs = r.runs(find(&r, "Text", 0), &Frame::root());
    assert_eq!(
        shape(&runs),
        [("a".into(), true), (" ".into(), false), ("b".into(), true)]
    );
}

/// Two links with no character between them stay two runs, each with its own link.
#[test]
fn two_touching_links_stay_two_runs() {
    let r = rt(&view(
        "<Text><Link to=\"a\">one</Link><Link to=\"b\">two</Link></Text>",
    ));
    let runs = r.runs(find(&r, "Text", 0), &Frame::root());
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].style.link, Some(find(&r, "Link", 0)));
    assert_eq!(runs[1].style.link, Some(find(&r, "Link", 1)));
}

/// Emoji, joiners, combining marks and mixed scripts in every prefix of a view never panic,
/// and the text stays within the limit.
#[test]
fn odd_text_in_every_prefix_never_panics() {
    let body = "<Heading>👩‍👩‍👧 e\u{301} 日本語</Heading><Text>العربية עברית {local.none} &amp; \u{200b}x</Text>";
    let src = view(body);
    for end in (0..=src.len()).filter(|e| src.is_char_boundary(*e)) {
        let r = rt(&src[..end]);
        for id in r.doc().preorder() {
            assert!(r.text(id, &Frame::root()).len() <= Limits::default().max_text);
        }
    }
}
