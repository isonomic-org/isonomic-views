// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A `Timer` whose constant period cannot run, or is below the least, is reported.

use views_catalog::check;
use views_ir::{Diagnostic, Severity};

fn diagnostics(every: &str) -> Vec<Diagnostic> {
    let src = format!(
        r#"<View version="0.1" local={{{{ n: 0, p: 2 }}}}><Timer every{every} onTick={{set(local.n, 1)}} /></View>"#
    );
    check(&src).diagnostics
}

#[test]
fn a_constant_period_that_never_runs_is_a_warning() {
    for every in [
        "={0}",
        "={-1}",
        "=\"0\"",
        "=\"-2.5\"",
        "={1/0}",
        "={null}",
        "={\"soon\"}",
        "={true}",
    ] {
        let ds = diagnostics(every);
        assert_eq!(ds.len(), 1, "every{every}: {ds:?}");
        let d = &ds[0];
        assert_eq!(
            (d.code.as_str(), d.severity),
            ("bad-value", Severity::Warning),
            "every{every}"
        );
        assert!(d.message.starts_with("every: "), "{}", d.message);
        assert!(d.message.contains("never runs"), "{}", d.message);
        assert!(d.node.is_some() && d.span.is_some(), "every{every}");
        assert!(d.hint.as_deref().is_some_and(|h| h.contains("0.1")));
    }
}

#[test]
fn a_period_below_the_least_says_what_it_is_held_to() {
    for every in ["={0.05}", "=\"0.01\"", "={\"0.0001\"}"] {
        let ds = diagnostics(every);
        assert_eq!(ds.len(), 1, "every{every}: {ds:?}");
        assert_eq!(ds[0].severity, Severity::Warning);
        assert!(
            ds[0].message.contains("runs every 0.1 seconds"),
            "{}",
            ds[0].message
        );
    }
}

#[test]
fn a_period_that_runs_or_is_read_from_state_is_clean() {
    for every in [
        "={0.1}",
        "={2}",
        "=\"2\"",
        "={\"2\"}",
        "={30 * 60}",
        "={local.p}",
    ] {
        assert!(diagnostics(every).is_empty(), "every{every}");
    }
}

#[test]
fn a_word_for_the_period_is_reported_once() {
    let ds = diagnostics("=\"soon\"");
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(
        (ds[0].code.as_str(), ds[0].severity),
        ("bad-value", Severity::Error)
    );
}

/// The guide says what a resume and a new `every` do to the period.
#[test]
fn the_guide_states_the_phase_after_a_pause_or_a_new_period() {
    let guide = views_catalog::authoring_guide(&[]);
    let start = guide.find("<Timer>").expect("Timer in the guide");
    let rest = &guide[start..];
    let block = rest[..rest.find("\n\n").unwrap_or(rest.len())].to_lowercase();
    assert!(block.contains("fresh period"), "{block}");
    assert!(block.contains("new `every`"), "{block}");
}
