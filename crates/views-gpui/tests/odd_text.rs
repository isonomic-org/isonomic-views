// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Odd text drawn in a headless window: an empty heading, text whose only expression is null,
//! text of spaces, a very long unbroken word, and emoji, combining marks and mixed scripts on
//! one line.
//!
//! A paragraph that holds a link is an element a test can find by the node's ID, so these
//! tests measure text by putting it inside a `Link`. Like `live.rs`, this file has its own
//! `main`: the UI platform must be created on the main thread.

mod odd_text_support;

use odd_text_support::Shown;
use ui::{point, px};

/// Given an empty heading, a `Text` whose only expression is null and a
/// `Text` of spaces between two paragraphs, when drawn, then the second paragraph sits
/// exactly where it sits when they are absent: text with nothing in it takes
/// no space and leaves no gap.
fn empty_text_takes_no_space() {
    let with = r#"<View version="0.1" local={{ none: null }}>
  <Text><Link to="doc:a">Before</Link></Text>
  <Heading></Heading>
  <Text>{local.none}</Text>
  <Text>   </Text>
  <Text><Link to="doc:b">After</Link></Text>
</View>"#;
    let without = r#"<View version="0.1" local={{ none: null }}>
  <Text><Link to="doc:a">Before</Link></Text>
  <Text><Link to="doc:b">After</Link></Text>
</View>"#;
    let mut a = Shown::new(with);
    let after_a = a.eid("Text", 3);
    let ya = a.bounds(after_a).expect("drawn").origin.y;
    let mut b = Shown::new(without);
    let after_b = b.eid("Text", 1);
    let yb = b.bounds(after_b).expect("drawn").origin.y;
    assert_eq!(ya, yb);
}

/// Given a 300-character word with no break in a column 48 steps wide, when
/// drawn, then the paragraph stays within the column and wraps onto several lines.
fn a_long_unbroken_word_wraps_inside_its_column() {
    let word = "x".repeat(300);
    let mut s = Shown::new(&format!(
        r#"<View version="0.1"><Col class="w-48">
  <Text><Link to="doc:a">Short</Link></Text>
  <Text><Link to="doc:a">{word}</Link></Text>
</Col></View>"#
    ));
    let short = s.eid("Text", 0);
    let line = s.bounds(short).expect("drawn");
    let long = s.eid("Text", 1);
    let b = s.bounds(long).expect("drawn");
    assert!(b.size.width <= line.size.width, "{b:?} against {line:?}");
    assert!(b.size.height > line.size.height * 3., "{b:?}");
}

/// Given a line of emoji, a combining accent, CJK, Arabic, Hebrew and Latin,
/// when drawn, then it is as tall as a line of Latin only, and selecting all of the view
/// gives the same characters back, no grapheme split.
fn mixed_scripts_keep_one_line_height_and_whole_graphemes() {
    let mixed = "Cafe\u{301} 😀 👩‍👩‍👧 日本語 العربية עברית end";
    let mut s = Shown::new(&format!(
        r#"<View version="0.1">
  <Text><Link to="doc:a">Latin only here</Link></Text>
  <Text><Link to="doc:a">{mixed}</Link></Text>
</View>"#
    ));
    let latin = s.eid("Text", 0);
    let mixed_id = s.eid("Text", 1);
    let a = s.bounds(latin).expect("drawn");
    let b = s.bounds(mixed_id).expect("drawn");
    assert_eq!(a.size.height, b.size.height);
    let all = s.drag(point(px(2.), px(2.)), point(px(716.), px(896.)));
    assert_eq!(all, format!("Latin only here\n{mixed}"));
}

fn main() {
    odd_text_support::run(&[
        ("empty_text_takes_no_space", empty_text_takes_no_space),
        (
            "a_long_unbroken_word_wraps_inside_its_column",
            a_long_unbroken_word_wraps_inside_its_column,
        ),
        (
            "mixed_scripts_keep_one_line_height_and_whole_graphemes",
            mixed_scripts_keep_one_line_height_and_whole_graphemes,
        ),
    ]);
}
