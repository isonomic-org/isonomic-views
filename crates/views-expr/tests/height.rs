// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Long chains such as `1 + 1 + 1` are not nesting to the parser, but evaluation walks them one
//! level at a time. The parser caps the height of the tree, so evaluation stays off the stack.

use std::collections::BTreeMap;

use views_expr::{Limits, MAX_HEIGHT, Value, deps, eval_str, parse};

/// Smaller than the 2 MB a spawned thread gets by default.
const STACK: usize = 1 << 20;

fn scope() -> BTreeMap<String, Value> {
    let mut a = BTreeMap::new();
    a.insert("a".to_string(), Value::Num(1.0));
    let mut m = BTreeMap::new();
    m.insert("shared".to_string(), Value::map(a));
    m
}

/// Run `f` on a thread with a small stack; a stack overflow aborts the test binary.
fn small_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(f)
        .expect("thread")
        .join()
        .expect("no panic");
}

fn chains(terms: usize) -> Vec<String> {
    vec![
        vec!["1"; terms].join("+"),
        vec!["1"; terms].join("-"),
        vec!["2"; terms].join("*"),
        vec!["\"a\""; terms].join("+"),
        vec!["true"; terms].join("&&"),
        vec!["null"; terms].join("??"),
        vec!["1"; terms].join("<"),
        format!("shared{}", ".a".repeat(terms - 1)),
        format!("[1]{}", "[0]".repeat(terms - 2)),
    ]
}

#[test]
fn long_chains_are_an_error_not_a_stack_overflow() {
    small_stack(|| {
        for src in chains(8_000) {
            let err = parse(&src).expect_err(&src[..12]);
            assert!(err.message.contains("too deeply"), "{err}");
            assert!(!err.incomplete, "more input cannot fix it");
            assert!(eval_str(&src, &scope(), Limits::default()).is_err());
        }
    });
}

#[test]
fn chains_at_the_limit_still_evaluate() {
    small_stack(|| {
        // A chain of n terms is a tree n levels tall (`[1]` is two: the list and the 1).
        for src in chains(MAX_HEIGHT) {
            let e = parse(&src).unwrap_or_else(|e| panic!("{}: {e}", &src[..12]));
            let _ = deps(&e);
            let _ = e.as_path();
            let copy = e.clone();
            assert_eq!(copy, e);
            let _ = eval_str(&src, &scope(), Limits::default());
        }
        let sum = vec!["1"; MAX_HEIGHT].join("+");
        assert_eq!(
            eval_str(&sum, &scope(), Limits::default()),
            Ok(Value::Num(MAX_HEIGHT as f64))
        );
        for src in chains(MAX_HEIGHT + 1) {
            assert!(parse(&src).is_err(), "{}", &src[..12]);
        }
    });
}

#[test]
fn nesting_and_chains_add_up() {
    // A chain inside parentheses inside a chain is as tall as both together.
    let inner = vec!["1"; 100].join("+");
    let outer = format!("({inner}){}", "+1".repeat(50));
    assert!(parse(&inner).is_ok());
    assert!(parse(&outer).is_err());
    let call = format!("max([{inner}]){}", "+1".repeat(50));
    assert!(parse(&call).is_err());
    let lambda = format!("map([1], x => {inner}){}", "+1".repeat(50));
    assert!(parse(&lambda).is_err());
    let cond = format!("true ? {inner} : 0");
    assert!(parse(&cond).is_ok());
    let tall = format!("({}) ? 1 : 0", vec!["1"; MAX_HEIGHT].join("+"));
    assert!(parse(&tall).is_err());
}

#[test]
fn many_short_formulas_side_by_side_are_fine() {
    // Width is not height: a long list of short items parses.
    let wide = format!("[{}]", vec!["1 + 1"; 900].join(","));
    assert!(parse(&wide).is_ok());
    let sum = format!("sum([{}])", vec!["2"; 900].join(","));
    assert_eq!(
        eval_str(&sum, &scope(), Limits::default()),
        Ok(Value::Num(1_800.0))
    );
}
