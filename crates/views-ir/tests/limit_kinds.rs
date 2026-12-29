// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every limit in `Limits` with a default, a stored form that reads whatever it lacks, and a
//! typed kind on every diagnostic that reports a limit.

use views_ir::{Diagnostic, Doc, LimitKind, Limits, Severity};

#[test]
fn an_empty_stored_form_reads_as_the_defaults() {
    let got: Limits =
        serde_json::from_str("{}").unwrap_or_else(|_| Limits::default().with_max_nodes(1));
    assert_eq!(got, Limits::default());
}

#[test]
fn a_partial_stored_form_fills_the_rest_with_defaults() {
    let got: Option<Limits> = serde_json::from_str(r#"{"max_nodes": 10, "max_timers": 2}"#).ok();
    assert_eq!(
        got,
        Some(Limits::default().with_max_nodes(10).with_max_timers(2))
    );
}

#[test]
fn a_stored_form_with_a_field_this_engine_does_not_know_still_reads() {
    let got: Option<Limits> = serde_json::from_str(r#"{"max_nodes": 10, "max_planets": 3}"#).ok();
    assert_eq!(got, Some(Limits::default().with_max_nodes(10)));
}

#[test]
fn every_limit_is_a_field_with_its_default() {
    let j = serde_json::to_value(Limits::default()).unwrap_or_default();
    for (k, v) in [
        ("max_nodes", 2_000),
        ("max_depth", 32),
        ("max_source", 256 * 1024),
        ("max_text", 16 * 1024),
        ("max_list", 500),
        ("max_chart_records", 20_000),
        ("max_expr_steps", 100_000),
        ("max_render_elements", 10_000),
        ("max_render_us", 50_000),
        ("max_state_values", 50_000),
        ("max_state_text", 1024 * 1024),
        ("max_record_fields", 500),
        ("max_notices", 3),
        ("max_notice_chars", 240),
        ("max_label_chars", 40),
        ("max_waiting", 16),
        ("max_timers", 16),
        ("min_timer_ms", 100),
        ("max_image_bytes", 8 * 1024 * 1024),
        ("max_form_fields", 500),
        ("max_inline_depth", 16),
        ("rate_window_ms", 10_000),
        ("max_notices_per_window", 6),
        ("max_questions_per_window", 3),
        ("max_requests_per_window", 20),
    ] {
        assert_eq!(j[k].as_u64(), Some(v), "{k}");
    }
    assert_eq!(j.as_object().map(|o| o.len()), Some(25));
    let back: Option<Limits> = serde_json::from_value(j).ok();
    assert_eq!(back, Some(Limits::default()));
}

#[test]
fn every_single_field_reads_alone() {
    let d = serde_json::to_value(Limits::default()).unwrap_or_default();
    for k in d.as_object().into_iter().flat_map(|o| o.keys()) {
        let one = serde_json::json!({ k.as_str(): 7 });
        let got: Option<Limits> = serde_json::from_value(one).ok();
        let j = serde_json::to_value(got).unwrap_or_default();
        assert_eq!(j[k.as_str()], 7, "{k}");
    }
}

#[test]
fn the_timer_floor_cannot_be_lowered() {
    assert_eq!(Limits::default().min_timer_seconds(), 0.1);
    assert_eq!(
        Limits::default().with_min_timer_ms(0).min_timer_seconds(),
        0.1
    );
    assert_eq!(
        Limits::default().with_min_timer_ms(500).min_timer_seconds(),
        0.5
    );
}

#[test]
fn builder_limit_diagnostics_carry_a_typed_kind() {
    let small = Limits::default()
        .with_max_nodes(3)
        .with_max_depth(2)
        .with_max_source(60)
        .with_max_text(4);
    let src = "<View><Col><Col><Col>x</Col></Col></Col><Text>longer</Text><A /><B /><C />";
    let d = Doc::parse(src, &small);
    let want = [
        ("limit-nodes", LimitKind::Nodes),
        ("limit-depth", LimitKind::Depth),
        ("limit-source", LimitKind::Source),
        ("limit-text", LimitKind::Text),
    ];
    let mut seen = 0;
    for x in d
        .diagnostics
        .iter()
        .filter(|x| x.code.starts_with("limit-"))
    {
        let kind = want.iter().find(|(c, _)| *c == x.code).map(|(_, k)| *k);
        assert_eq!(x.limit, kind, "{}", x.code);
        seen += 1;
    }
    assert!(seen >= 3, "{:?}", d.diagnostics);
}

#[test]
fn a_parse_diagnostic_is_not_a_limit() {
    let d = Doc::parse("<View><Text>open", &Limits::default());
    assert!(!d.diagnostics.is_empty());
    assert!(d.diagnostics.iter().all(|x| x.limit.is_none()));
}

#[test]
fn the_kind_is_written_with_the_diagnostic_and_read_back() {
    let d = Diagnostic::new("limit-rate", Severity::Warning, "too many");
    let j = serde_json::to_value(&d).unwrap_or_default();
    assert_eq!(j["limit"], "rate");
    let plain = Diagnostic::new("action", Severity::Warning, "failed");
    let j2 = serde_json::to_value(&plain).unwrap_or_default();
    assert!(j2.get("limit").is_none());
    let back: Option<Diagnostic> = serde_json::from_value(j).ok();
    assert_eq!(back.and_then(|b| b.limit), Some(LimitKind::Rate));
    let set = Diagnostic::new("limit", Severity::Warning, "x").with_limit(LimitKind::Timers);
    assert_eq!(set.limit, Some(LimitKind::Timers));
}
