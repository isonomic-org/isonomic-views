// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Comments in read text: a comment leaves no node, so it adds no space either.

use std::rc::Rc;

use views_ir::{Doc, Limits};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime};

fn text_of_first(src: &str) -> String {
    let limits = Limits::default();
    let rt = Runtime::new(
        Doc::parse(src, &limits),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        limits,
    );
    let id = rt
        .doc()
        .preorder()
        .into_iter()
        .find(|id| rt.doc().nodes[id].tag == "Text")
        .expect("a Text");
    rt.text(id, &Frame::root())
}

/// Given `<Text>ab<!-- note -->cd</Text>`, when its text is read, then it is
/// `abcd`, since a comment leaves nothing, not even a space.
#[test]
fn a_comment_inside_a_word_adds_no_space() {
    assert_eq!(
        text_of_first("<View><Text>ab<!-- note -->cd</Text></View>"),
        "abcd"
    );
}

/// Given `<Text>a <!-- note --> b</Text>`, when its text is read, then it is
/// `a b` with one space, as if the comment were not there.
#[test]
fn a_comment_between_spaced_words_leaves_one_space() {
    assert_eq!(
        text_of_first("<View><Text>a <!-- note --> b</Text></View>"),
        "a b"
    );
}

/// Given a comment between two styled spans of spaced words, when the text is read, then the
/// words keep one space between them.
#[test]
fn spaced_words_around_a_comment_and_inline_tags_keep_one_space() {
    assert_eq!(
        text_of_first("<View><Text>a <!-- x --> <Strong>b</Strong> <!-- y -->c</Text></View>"),
        "a b c"
    );
}

/// Given a comment between text and an inline element or an expression, when the text is
/// read, then the comment adds no space.
#[test]
fn a_comment_beside_an_inline_tag_or_an_expression_adds_no_space() {
    for src in [
        "<Text>ab<!-- c --><Strong>cd</Strong></Text>",
        "<Text><Strong>ab</Strong><!-- c -->cd</Text>",
        "<Text>ab<!-- c -->{'cd'}</Text>",
        "<Text>{'ab'}<!-- c -->cd</Text>",
    ] {
        assert_eq!(
            text_of_first(&format!("<View>{src}</View>")),
            "abcd",
            "{src}"
        );
    }
}

/// Given whitespace alone between two comments, when the text is read, then it is still one
/// space between the words.
#[test]
fn whitespace_between_two_comments_is_one_space() {
    for src in [
        "<Text>a<!-- c --> <!-- d -->b</Text>",
        "<Text>a<!-- c -->\n<!-- d -->b</Text>",
        "<Text>a<!-- c --> <!-- d --><Strong>b</Strong></Text>",
        "<Text><Strong>a</Strong><!-- c --> <!-- d -->b</Text>",
    ] {
        assert_eq!(
            text_of_first(&format!("<View>{src}</View>")),
            "a b",
            "{src}"
        );
    }
}

/// Given text that starts or ends with an ideographic or a no-break space, when it is read,
/// then those spaces are kept: only ASCII whitespace is trimmed at the ends.
#[test]
fn only_ascii_whitespace_is_trimmed_at_the_ends() {
    assert_eq!(
        text_of_first("<View><Text> \u{3000}a\u{a0} </Text></View>"),
        "\u{3000}a\u{a0}"
    );
    assert_eq!(
        text_of_first("<View><Text>&nbsp;a&nbsp;</Text></View>"),
        "\u{a0}a\u{a0}"
    );
}

/// Given a comment directly between two expressions or two inline tags, when the text is
/// read, then the comment adds nothing; whitespace beside it still reads as one space.
#[test]
fn a_comment_between_two_expressions_or_inline_tags_adds_no_space() {
    for (src, want) in [
        ("<Text>{1}<!-- note -->{2}</Text>", "12"),
        ("<Text>{1}<!-- a --><!-- b -->{2}</Text>", "12"),
        ("<Text><Strong>a</Strong><!-- c --><Em>b</Em></Text>", "ab"),
        ("<Text>{'a'}<!-- c --><Strong>b</Strong></Text>", "ab"),
        ("<Text><Strong>a</Strong><!-- c -->{'b'}</Text>", "ab"),
        ("<Text>{1} <!-- c -->{2}</Text>", "1 2"),
        ("<Text>{1}<!-- c --> {2}</Text>", "1 2"),
        ("<Text>{1}<!-- c -->\n<!-- d -->{2}</Text>", "1 2"),
        ("<Text><Strong>a</Strong><!-- c --> <Em>b</Em></Text>", "a b"),
    ] {
        assert_eq!(
            text_of_first(&format!("<View>{src}</View>")),
            want,
            "{src}"
        );
    }
}

/// Given the same comment streamed in byte by byte between two expressions, when each
/// prefix's text is read, then no prefix shows a space between the values.
#[test]
fn a_streamed_comment_between_expressions_never_reads_as_a_space() {
    let src = "<View><Text>{1}<!-- note -->{2}</Text></View>";
    for end in 1..=src.len() {
        let text = text_of_first_or_empty(&src[..end]);
        assert!(!text.contains(' '), "{:?} reads {text:?}", &src[..end]);
    }
}

fn text_of_first_or_empty(src: &str) -> String {
    if src.contains("<Text>") {
        text_of_first(src)
    } else {
        String::new()
    }
}
