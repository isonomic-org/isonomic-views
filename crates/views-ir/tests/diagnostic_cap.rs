// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! One mistake repeated many times is reported once with a count, and no code floods a list;
//! the list of codes is stable and well formed.

use views_ir::{CODES, Diagnostic, MAX_PER_CODE, Severity, Span, cap, code_meaning, is_code};

fn d(code: &str, severity: Severity, message: &str, at: usize) -> Diagnostic {
    Diagnostic::new(code, severity, message).at(Span {
        start: at,
        end: at + 1,
    })
}

#[test]
fn the_same_mistake_is_reported_once_with_a_count() {
    let list: Vec<Diagnostic> = (0..500)
        .map(|i| {
            d(
                "unknown-component",
                Severity::Error,
                "<Txt> is not in the catalog",
                i,
            )
        })
        .collect();
    let out = cap(list);
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(
        out[0].message,
        "<Txt> is not in the catalog (and 499 more like it)"
    );
    assert_eq!(out[0].span, Some(Span { start: 0, end: 1 }));
}

#[test]
fn a_different_hint_is_a_different_mistake() {
    let a = d("unknown-prop", Severity::Warning, "m", 0).hint("did you mean 'max'?");
    let b = d("unknown-prop", Severity::Warning, "m", 1).hint("did you mean 'min'?");
    assert_eq!(cap(vec![a.clone(), b.clone()]), vec![a, b]);
}

#[test]
fn many_different_mistakes_of_one_code_are_summed_up() {
    let list: Vec<Diagnostic> = (0..50)
        .map(|i| {
            d(
                "unknown-prop",
                Severity::Warning,
                &format!("no prop p{i}"),
                i,
            )
        })
        .collect();
    let out = cap(list.clone());
    assert_eq!(out.len(), MAX_PER_CODE);
    assert_eq!(out[..MAX_PER_CODE - 1], list[..MAX_PER_CODE - 1]);
    let last = &out[MAX_PER_CODE - 1];
    assert_eq!(last.code, "unknown-prop");
    assert_eq!(last.severity, Severity::Warning);
    assert_eq!(
        last.message,
        format!("and {} more like these", 50 - (MAX_PER_CODE - 1))
    );
    assert_eq!(last.span, list[MAX_PER_CODE - 1].span);
    assert_eq!(last.hint, None);
}

#[test]
fn the_summary_counts_folded_repeats_too() {
    let mut list: Vec<Diagnostic> = (0..MAX_PER_CODE + 1)
        .map(|i| d("bad-class", Severity::Error, &format!("word {i}"), i))
        .collect();
    // Three more of the last word.
    for k in 0..3 {
        list.push(d(
            "bad-class",
            Severity::Error,
            &format!("word {MAX_PER_CODE}"),
            100 + k,
        ));
    }
    let out = cap(list);
    assert_eq!(out.len(), MAX_PER_CODE);
    assert_eq!(out[MAX_PER_CODE - 1].message, "and 5 more like these");
}

#[test]
fn codes_and_severities_are_capped_apart_and_ok_is_kept() {
    let mut list = Vec::new();
    for i in 0..40 {
        list.push(d("bad-value", Severity::Warning, &format!("w{i}"), i));
        list.push(d("bad-class", Severity::Error, &format!("c{i}"), i));
    }
    list.push(d("bad-value", Severity::Error, "the one error", 99));
    let out = cap(list);
    let count = |code: &str, s: Severity| {
        out.iter()
            .filter(|x| x.code == code && x.severity == s)
            .count()
    };
    assert_eq!(count("bad-value", Severity::Warning), MAX_PER_CODE);
    assert_eq!(count("bad-class", Severity::Error), MAX_PER_CODE);
    assert_eq!(count("bad-value", Severity::Error), 1);
    assert!(out.iter().any(|x| x.message == "the one error"));
}

#[test]
fn a_short_list_is_unchanged_and_capping_twice_changes_nothing() {
    let short: Vec<Diagnostic> = (0..MAX_PER_CODE)
        .map(|i| d("misplaced", Severity::Error, &format!("m{i}"), i))
        .collect();
    assert_eq!(cap(short.clone()), short);
    let mut long = Vec::new();
    for i in 0..300 {
        long.push(d("misplaced", Severity::Error, &format!("m{}", i % 37), i));
        long.push(d(
            "bare-text",
            Severity::Warning,
            "text directly inside <Col>",
            i,
        ));
    }
    let once = cap(long);
    assert_eq!(cap(once.clone()), once);
    assert_eq!(cap(Vec::new()), Vec::new());
}

#[test]
fn the_code_list_is_sorted_unique_and_kebab_case() {
    assert!(
        CODES.windows(2).all(|w| w[0].0 < w[1].0),
        "sorted and unique"
    );
    for (code, meaning) in CODES {
        assert!(
            code.split('-')
                .all(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_lowercase())),
            "{code}"
        );
        assert!(!meaning.is_empty() && !meaning.ends_with('.'), "{code}");
        assert!(is_code(code));
        assert_eq!(code_meaning(code), Some(*meaning));
    }
    assert!(!is_code("no-such-code"));
    assert_eq!(code_meaning(""), None);
}

#[test]
fn up_to_the_cap_identical_ones_are_all_kept() {
    let list: Vec<Diagnostic> = (0..MAX_PER_CODE)
        .map(|i| d("misplaced", Severity::Error, "same", i))
        .collect();
    assert_eq!(cap(list.clone()), list);
    let mut over = list;
    over.push(d("misplaced", Severity::Error, "same", 99));
    let out = cap(over);
    assert_eq!(out.len(), 1);
    assert_eq!(
        out[0].message,
        format!("same (and {MAX_PER_CODE} more like it)")
    );
}
