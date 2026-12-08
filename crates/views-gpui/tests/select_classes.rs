// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests, without a window, for the classes that turn text selection off and on
//!: what the renderer reads from a class attribute, and what the validator says.
//! This file uses the normal test harness and needs no lines in `Cargo.toml`.

use views_catalog::{Utility, check, parse_class};
use views_gpui::style::selectable;

fn codes(src: &str) -> Vec<String> {
    check(src).diagnostics.into_iter().map(|d| d.code).collect()
}

/// Given class attributes with `select-none`, `select-text`, both, neither,
/// or other words around them, when the renderer reads them, then `select-none` turns
/// selection off, `select-text` on, the last of the two wins, and other words say nothing.
#[test]
fn the_last_selection_word_of_a_class_decides() {
    assert_eq!(selectable(None), None);
    assert_eq!(selectable(Some("")), None);
    assert_eq!(selectable(Some("p-4 gap-2")), None);
    assert_eq!(selectable(Some("select-none")), Some(false));
    assert_eq!(selectable(Some("select-text")), Some(true));
    assert_eq!(selectable(Some("select-none p-4 select-text")), Some(true));
    assert_eq!(
        selectable(Some("select-text  select-none\tw-full")),
        Some(false)
    );
    // A word the catalog does not know is ignored, not read as a selection word.
    assert_eq!(selectable(Some("select-all select-none")), Some(false));
    assert_eq!(selectable(Some("select-auto")), None);
}

/// Given `select-none` and `select-text` on elements, when the view is
/// validated, then neither is reported, while a near miss such as `select-all` is a
/// `bad-class` error.
#[test]
fn the_validator_knows_both_words_and_rejects_near_misses() {
    let ok = r#"<View version="0.1"><Col class="select-none"><Text class="select-text">Hi</Text></Col></View>"#;
    assert!(
        !codes(ok).contains(&"bad-class".to_string()),
        "{:?}",
        codes(ok)
    );
    let bad = r#"<View version="0.1"><Text class="select-all">Hi</Text></View>"#;
    assert!(
        codes(bad).contains(&"bad-class".to_string()),
        "{:?}",
        codes(bad)
    );
    let (ok, bad) = parse_class("select-none select-text select-all");
    assert_eq!(ok, vec![Utility::SelectNone, Utility::SelectText]);
    assert_eq!(bad, vec!["select-all".to_string()]);
}

/// Given many class attributes made from selection words, other utilities,
/// unknown words and odd white space, when the renderer reads each, then nothing panics
/// and the answer is always the last selection word in the attribute.
#[test]
fn any_class_attribute_reads_as_its_last_selection_word() {
    const WORDS: [&str; 8] = [
        "select-none",
        "select-text",
        "p-4",
        "w-full",
        "select-",
        "SELECT-NONE",
        "x\u{301}",
        "",
    ];
    const GAPS: [&str; 4] = [" ", "\t", "\n", "  "];
    let mut seed: u32 = 11;
    let mut next = |m: usize| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 8) as usize % m
    };
    for _ in 0..2000 {
        let n = next(6);
        let mut class = String::new();
        let mut want = None;
        for _ in 0..n {
            let w = WORDS[next(WORDS.len())];
            class.push_str(w);
            class.push_str(GAPS[next(GAPS.len())]);
            match w {
                "select-none" => want = Some(false),
                "select-text" => want = Some(true),
                _ => {}
            }
        }
        assert_eq!(selectable(Some(&class)), want, "{class:?}");
    }
}
