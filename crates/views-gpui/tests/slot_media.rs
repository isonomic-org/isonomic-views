// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless view tests for `Slot`: a ratio that keeps the box, focus order through host
//! content, and media drawn as a slot.

#[path = "slot_support/mod.rs"]
mod slot_support;

use std::rc::Rc;

use slot_support::Shown;
use views_runtime::DenyAll;

/// The top of the probe below one slot of the given props whose content is not ready.
fn probe_below(props: &str) -> (f32, f32) {
    let src = format!(
        r#"<View version="0.1" local={{{{ h: "lg" }}}}><Slot name="a" {props} /><Slot name="probe" /></View>"#
    );
    Shown::granting(&src, &["a", "probe"], &[]).probe()
}

/// Given a granted slot with `ratio="16/9"` whose content is not ready, when
/// the pane draws, then the skeleton is as high as nine sixteenths of its width.
fn a_slot_box_keeps_its_ratio() {
    let (base, width) = probe_below("height=\"xs\"");
    let top = probe_below("ratio=\"16/9\"").0;
    let want = width * 9. / 16. - views_catalog::size_px("xs");
    assert!((top - base - want).abs() < 1., "{} != {want}", top - base);
}

/// Given a slot and an image with the same ratio, when neither has its
/// content, then both hold the same box, as the framework's aspect ratio gives it.
fn a_slot_ratio_matches_an_image_ratio() {
    let slot = probe_below("ratio=\"16/9\"").0;
    let src = r#"<View version="0.1"><Image asset="none" alt="x" ratio="16/9" /><Slot name="probe" /></View>"#;
    let image = Shown::granting(src, &["probe"], &[]).probe().0;
    assert!((slot - image).abs() < 1., "{slot} != {image}");
}

/// Given two slots whose host content each takes focus, with text between,
/// when focus is in the first and moves forward and back, then it goes to the second and
/// returns to the first: document order.
fn focus_moves_through_host_content_in_document_order() {
    let src = r#"<View version="0.1"><Slot name="focus-a" /><Text>between</Text><Slot name="focus-b" /></View>"#;
    let mut s = Shown::granting(src, &["focus-a", "focus-b"], &["focus-a", "focus-b"]);
    let a = s.seen.borrow().focus.get("focus-a").cloned().expect("a");
    s.cx.update_window(s.h, |_, window, cx| window.focus(&a, cx))
        .expect("focus");
    s.frame();
    assert!(s.focused("focus-a"));
    s.cx.update_window(s.h, |_, window, cx| window.focus_next(cx))
        .expect("next");
    s.frame();
    assert!(s.focused("focus-b"), "forward goes to the second slot");
    s.cx.update_window(s.h, |_, window, cx| window.focus_prev(cx))
        .expect("prev");
    s.frame();
    assert!(s.focused("focus-a"), "back returns to the first");
}

/// Given `<Slot name="intro-video" label="Introduction" height="md">`, when one
/// host grants it and another denies it, then the first hands the request to the content and
/// lists it in `slots_shown`, the second never asks the content and records `host-denied`.
fn a_media_slot_works_as_any_slot() {
    let src = r#"<View version="0.1"><Text>Intro</Text><Slot name="intro-video" label="Introduction" height="md" /></View>"#;
    let mut on = Shown::granting(src, &["intro-video"], &["intro-video"]);
    assert_eq!(on.shown_slots().len(), 1);
    assert_eq!(on.seen.borrow().calls[0].name, "intro-video");
    let mut off = Shown::new(src, Rc::new(DenyAll), &["intro-video"]);
    assert!(off.seen.borrow().calls.is_empty());
    assert!(off.codes().contains(&"host-denied".to_string()));
    let (a, b) = (on.nodes("Text")[0], off.nodes("Text")[0]);
    assert_eq!(on.shown(a), off.shown(b));
}

/// The tests, in the order they run.
const TESTS: &[(&str, fn())] = &[
    ("a_slot_box_keeps_its_ratio", a_slot_box_keeps_its_ratio),
    (
        "a_slot_ratio_matches_an_image_ratio",
        a_slot_ratio_matches_an_image_ratio,
    ),
    (
        "focus_moves_through_host_content_in_document_order",
        focus_moves_through_host_content_in_document_order,
    ),
    (
        "a_media_slot_works_as_any_slot",
        a_media_slot_works_as_any_slot,
    ),
];

/// Runs every test whose name contains the first non-flag argument, like the standard harness.
fn main() {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    let mut failed = Vec::new();
    let mut ran = 0;
    for (name, test) in TESTS {
        if filter.as_deref().is_some_and(|f| !name.contains(f)) {
            continue;
        }
        ran += 1;
        let ok = std::panic::catch_unwind(test).is_ok();
        println!("test {name} ... {}", if ok { "ok" } else { "FAILED" });
        if !ok {
            failed.push(*name);
        }
    }
    let verdict = if failed.is_empty() { "ok" } else { "FAILED" };
    println!(
        "\ntest result: {verdict}. {} passed; {} failed",
        ran - failed.len(),
        failed.len()
    );
    if !failed.is_empty() {
        std::process::exit(1);
    }
}
