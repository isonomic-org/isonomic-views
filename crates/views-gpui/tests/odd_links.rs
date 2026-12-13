// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Odd inline content drawn in a headless window: a link that wraps over two lines, two links
//! that touch, and a link whose target the host denies.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

mod links_support;

use links_support::{LONG, Shown, TOUCHING, over, view, window};
use views_gpui::LinkLook;

/// Given a link that wraps over two lines in a narrow window, when the pointer
/// walks over the paragraph, then the link is under the pointer on both lines and its look is
/// Hover on the second line: every line of a wrapped link lights up.
fn a_wrapped_link_is_one_link_on_both_lines() {
    let mut s = Shown::new(LONG, 200., 600.);
    let para = s.eid("Text", 2);
    let b = s.bounds(para);
    let link = s.node("Link", 2);
    let points = s.points_over(b, link, 6.);
    let mut rows: Vec<i32> = points.iter().map(|p| f32::from(p.y) as i32).collect();
    rows.dedup();
    assert!(rows.len() >= 2, "the link was found on rows {rows:?}");
    let last = *points.last().expect("a point");
    s.move_to(last, None);
    assert_eq!(s.look(link), LinkLook::Hover);
}

/// Given two links that touch, when the pointer is over the first, then the
/// first is Hover and the second Rest, and the other way round.
fn two_touching_links_hover_alone() {
    let mut s = window(TOUCHING);
    let (one, two) = (s.node("Link", 0), s.node("Link", 1));
    let a = over(&mut s, 0, 0);
    s.move_to(a, None);
    assert_eq!(
        (s.look(one), s.look(two)),
        (LinkLook::Hover, LinkLook::Rest)
    );
    let b = over(&mut s, 0, 1);
    s.move_to(b, None);
    assert_eq!(
        (s.look(one), s.look(two)),
        (LinkLook::Rest, LinkLook::Hover)
    );
}

/// Given a host that denies every target, when a link with `to` is pressed and
/// released, then nothing opens, the link is not left pressed, and the pane reports a
/// diagnostic that names the target.
fn a_denied_target_is_reported() {
    let src = view("<Text>Read or <Link to=\"doc:plans\">compare plans</Link>.</Text>");
    let mut s = Shown::denied(&src, 720., 600.);
    let link = s.node("Link", 0);
    let at = over(&mut s, 0, 0);
    s.click(at);
    assert_ne!(s.look(link), LinkLook::Pressed);
    let pane = s.pane.clone();
    let d = s.cx.update(|cx| pane.read(cx).diagnostics());
    assert!(
        d.iter().any(|d| d.message.contains("doc:plans")),
        "no diagnostic names the denied target: {d:?}"
    );
}

fn main() {
    let tests: &[(&str, fn())] = &[
        (
            "a_wrapped_link_is_one_link_on_both_lines",
            a_wrapped_link_is_one_link_on_both_lines,
        ),
        (
            "two_touching_links_hover_alone",
            two_touching_links_hover_alone,
        ),
        ("a_denied_target_is_reported", a_denied_target_is_reported),
    ];
    let mut failed = 0;
    for (name, test) in tests {
        let ok = std::panic::catch_unwind(test).is_ok();
        println!("{name}: {}", if ok { "pass" } else { "fail" });
        failed += usize::from(!ok);
    }
    println!(
        "odd_links: {} passed, {failed} failed",
        tests.len() - failed
    );
    if failed > 0 {
        std::process::exit(1);
    }
}
