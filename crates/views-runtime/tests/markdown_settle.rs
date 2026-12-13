// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A `Markdown` body while it streams: what the end of the text so far leaves open is closed
//! or held back before it is drawn, so no frame shows raw syntax.

use views_runtime::markdown::settle;

/// Bold, a link, a fence and a table row cut by the stream: the bold and the fence are
/// closed, the link shows its words without the bracket, and the half row is held back.
#[test]
fn half_written_markdown_is_settled_before_it_is_drawn() {
    let cases = [
        ("Some **bo", "Some **bo**"),
        ("Here is some **bold tex", "Here is some **bold tex**"),
        ("**first** and **second", "**first** and **second**"),
        ("See [the te", "See the te"),
        ("See [the terms](doc:te", "See the terms"),
        ("See [the terms]", "See the terms"),
        ("A picture ![a cat](ca", "A picture "),
        ("```rust\nlet a", "```rust\nlet a\n```"),
        ("```\nx\n``", "```\nx\n```"),
        ("| a | b |\n|---|---|\n| 1 |", "| a | b |\n|---|---|"),
        (
            "| a | b |\n|---|---|\n| 1 | 2 |",
            "| a | b |\n|---|---|\n| 1 | 2 |",
        ),
        ("Intro\n| a | b |", "Intro"),
        ("Run `cargo te", "Run `cargo te`"),
        ("Intro **", "Intro "),
        ("Ends in \\", "Ends in "),
        ("* one\n* two *it", "* one\n* two *it*"),
        ("a snake_case name", "a snake_case name"),
        ("Just text", "Just text"),
    ];
    for (cut, want) in cases {
        assert_eq!(settle(cut, false), want, "{cut:?}");
    }
}

/// Every prefix of a body with bold, a link, a fence and a table: nothing panics, bold
/// markers outside code come in pairs, fences come in pairs, and no `[` is left open.
#[test]
fn every_settled_prefix_is_balanced() {
    let src = "Intro **bold** and [a link](doc:x).\n\n```rust\nlet a = 1;\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\nÉté ~~old~~ *new* `code` _here_ 😀\n";
    for end in (0..=src.len()).filter(|e| src.is_char_boundary(*e)) {
        let s = settle(&src[..end], false);
        assert_eq!(s.matches("```").count() % 2, 0, "{s:?}");
        let prose: String = s.split("```").step_by(2).collect();
        assert_eq!(prose.matches("**").count() % 2, 0, "{s:?}");
        assert_eq!(prose.matches("~~").count() % 2, 0, "{s:?}");
        assert!(prose.rfind('[') <= prose.rfind(']'), "{s:?}");
    }
}

/// A complete body comes back unchanged, and settling a settled prefix changes nothing.
#[test]
fn settling_is_the_identity_on_complete_text_and_idempotent() {
    let src = "A **b** [c](doc:c) `d` ~~e~~\n\n```\nx\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |";
    assert_eq!(settle(src, true), src);
    for end in 0..=src.len() {
        let once = settle(&src[..end], false);
        assert_eq!(settle(&once, false), once, "{:?}", &src[..end]);
    }
}

/// Text above the last block is never changed, so what is already drawn stays put.
#[test]
fn only_the_last_block_is_touched() {
    let first = "Odd **marks [here\n\n";
    let s = settle(&format!("{first}and **now"), false);
    assert!(s.starts_with(first), "{s:?}");
    assert_eq!(s, format!("{first}and **now**"));
}

/// A 16 KB body cut inside bold text grows by its closers only.
#[test]
fn settling_a_long_body_adds_only_the_closers() {
    let long = format!("{}**open", "word ".repeat(16 * 1024 / 5));
    let s = settle(&long, false);
    assert!(s.len() <= long.len() + 16, "{} > {}", s.len(), long.len());
}

/// Random bodies of markers and text never panic and settle to themselves.
#[test]
fn random_bodies_never_panic() {
    const PARTS: &[&str] = &[
        "*", "**", "_", "~~", "`", "```", "[", "]", "(", ")", "!", "|", "\\", "\n", " ", "a", "é",
        "😀", "-", "#",
    ];
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    for _ in 0..5000 {
        let mut s = String::new();
        for _ in 0..(seed % 24) {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            s.push_str(PARTS[(seed % PARTS.len() as u64) as usize]);
        }
        let once = settle(&s, false);
        assert_eq!(settle(&once, false), once, "{s:?}");
    }
}
