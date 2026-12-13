// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A theme switch while something is open: a dialog stays open and a notice stays shown, and
//! the chart series still stand out from the dark background.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

mod theme_support;

use theme_support::{Shown, contrast, tokens, view};

/// Given a view with an open `Dialog`, when the host switches the theme to dark and back,
/// then the dialog stays open each time and no diagnostic appears.
fn a_theme_switch_keeps_a_dialog_open() {
    let src = r#"<View version="0.1" local={{ open: false }}>
  <Button onClick={set(local.open, true)}>Open</Button>
  <Dialog bind={local.open} title="Settings"><Text>Inside</Text></Dialog>
</View>"#;
    let mut s = Shown::new(src, false);
    s.dispatch("Button", 0, "onClick");
    assert_eq!(s.overlays().0, 1, "the dialog opened");
    s.switch(true);
    assert_eq!(s.overlays().0, 1, "open after the switch to dark");
    assert!(s.overlays().1);
    s.switch(false);
    assert_eq!(s.overlays().0, 1, "open after the switch back");
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given a notice shown by `notify` after the reader presses a button, when the host switches
/// the theme to dark, then the notice is still shown, once.
fn a_theme_switch_keeps_a_notice() {
    let src = view(r#"<Button onClick={notify("Saved", "success")}>Save</Button>"#);
    let mut s = Shown::new(&src, false);
    // The button sits at the top left of the window.
    s.press(30.0, 20.0);
    assert_eq!(s.overlays().2, 1, "the notice shows");
    s.switch(true);
    assert_eq!(s.overlays().2, 1, "the notice shows after the switch");
}

/// Given the five chart series colours in dark, when each is compared with the background,
/// then each reaches a contrast of 3 to 1, the minimum for marks.
fn chart_series_stand_out_from_the_dark_background() {
    let t = tokens(true);
    let low: Vec<(usize, f32)> = (t.chart.iter())
        .map(|c| contrast(*c, t.background))
        .enumerate()
        .filter(|(_, r)| *r < 3.0)
        .collect();
    assert!(low.is_empty(), "series below 3 to 1 in dark: {low:?}");
}

const TESTS: &[(&str, fn())] = &[
    (
        "a_theme_switch_keeps_a_dialog_open",
        a_theme_switch_keeps_a_dialog_open,
    ),
    (
        "a_theme_switch_keeps_a_notice",
        a_theme_switch_keeps_a_notice,
    ),
    (
        "chart_series_stand_out_from_the_dark_background",
        chart_series_stand_out_from_the_dark_background,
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
