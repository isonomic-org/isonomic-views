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
