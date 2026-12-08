// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A chain of operators or member reads is bounded like nested brackets: a 16 KB formula such
//! as `1+1+1…` or `a.b.b…` is the parse error "expression nested too deeply", so evaluating,
//! walking or dropping a tree can never overflow the stack. A tree that parses is leaked with
//! `std::mem::forget` in the refusal checks, so a regression fails cleanly instead of taking
//! the test binary down; the small-stack test runs in a child process.

use std::process::Command;

use views_expr::{Empty, Limits, Value, deps, evaluate, parse};

/// A formula of about `bytes` bytes: `head` followed by `step` repeated.
fn chain(head: &str, step: &str, bytes: usize) -> String {
    let mut s = String::from(head);
    while s.len() + step.len() <= bytes {
        s.push_str(step);
    }
    s
}

/// Parse and report whether it was refused as too deep. A tree that parses is leaked so that
/// dropping it cannot overflow the stack.
fn refused_as_too_deep(src: &str) -> bool {
    match parse(src) {
        Ok(e) => {
            std::mem::forget(e);
            false
        }
        Err(e) => e.message.contains("nested too deeply") && !e.incomplete,
    }
}

/// Given a 16 KB chain `1+1+1+…`, when it is parsed, then it is a parse error
/// "expression nested too deeply", not flagged incomplete.
#[test]
fn a_16_kb_chain_of_additions_is_a_parse_error() {
    assert!(refused_as_too_deep(&chain("1", "+1", 16 * 1024)));
}

/// Given 16 KB chains of member reads, indexes, `&&` and `??`, when each is
/// parsed, then each is a parse error "expression nested too deeply".
#[test]
fn chains_of_member_reads_indexes_and_logic_are_parse_errors() {
    for (head, step) in [("a", ".b"), ("a", "[0]"), ("a", "&&a"), ("a", "??a")] {
        let src = chain(head, step, 16 * 1024);
        assert!(refused_as_too_deep(&src), "{head}{step}…");
    }
}

/// Given a chain of 200 additions, inside the limit of 256, when it is
/// parsed and evaluated, then it is accepted and gives 200, so real formulas still work.
#[test]
fn a_chain_inside_the_limit_still_parses_and_evaluates() {
    let src = chain("1", "+1", 399);
    let e = parse(&src).unwrap();
    assert_eq!(
        evaluate(&e, &Empty, Limits::default()),
        Ok(Value::Num(200.0))
    );
    let e = parse(&chain("local", ".b", 5 + 2 * 200)).unwrap();
    assert_eq!(deps(&e).len(), 1);
}

/// Run by `a_long_chain_cannot_take_the_process_down_on_a_small_stack` in a child process:
/// on a 256 KB thread, parse, evaluate, walk and drop both 16 KB chains.
#[test]
#[ignore = "run in a child process by the test below"]
fn child_parses_long_chains_on_a_small_stack() {
    let worker = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            for (head, step) in [("1", "+1"), ("a", ".b")] {
                if let Ok(e) = parse(&chain(head, step, 16 * 1024)) {
                    let _ = evaluate(&e, &Empty, Limits::default());
                    let _ = deps(&e);
                    drop(e);
                }
            }
        })
        .unwrap();
    worker.join().unwrap();
}

/// Given both 16 KB chains handled on a 256 KB stack in a child process, when the
/// child parses, evaluates, walks and drops them, then it exits normally instead of aborting
/// with a stack overflow.
#[test]
fn a_long_chain_cannot_take_the_process_down_on_a_small_stack() {
    let exe = std::env::current_exe().unwrap();
    let out = Command::new(exe)
        .args([
            "--exact",
            "child_parses_long_chains_on_a_small_stack",
            "--ignored",
            "--test-threads=1",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "the child ended with {:?}: {}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
            .lines()
            .find(|l| l.contains("overflow"))
            .unwrap_or("")
    );
}

/// Given a 256 KB chain `1+1+…`, the largest source a view may hold, when it is parsed, then
/// it is refused.
#[test]
fn the_longest_chain_is_refused() {
    assert!(refused_as_too_deep(&chain("1", "+1", 256 * 1024)));
}

/// Given 49 nested brackets and a chain of 300 unary minus signs, when parsed,
/// then both are refused as too deep, as they are today.
#[test]
fn brackets_and_prefix_operators_are_already_bounded() {
    let brackets = "(".repeat(49) + "1" + &")".repeat(49);
    assert!(refused_as_too_deep(&brackets));
    assert!(refused_as_too_deep(&("-".repeat(300) + "1")));
}
