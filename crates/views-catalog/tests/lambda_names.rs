// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Lambda parameters at the validator: one named like a scope is reported, and a misspelt
//! one is offered as the hint.

use views_catalog::check;
use views_ir::Diagnostic;

fn diags(body: &str) -> Vec<Diagnostic> {
    let src = format!(r#"<View version="0.1" local={{{{ rows: [1, 2], n: 0 }}}}>{body}</View>"#);
    check(&src).diagnostics
}

fn codes(body: &str) -> Vec<String> {
    diags(body).into_iter().map(|d| d.code).collect()
}

/// Given a lambda whose parameter is named like a scope or `event`, when checked, then the
/// writer is warned with `shadowed-name`, since inside the lambda the name is the parameter.
#[test]
fn a_lambda_parameter_named_like_a_scope_is_reported() {
    for name in ["local", "shared", "data", "request", "event"] {
        let d = diags(&format!(
            "<Text>{{join(map(local.rows, {name} => {name} + 1), ', ')}}</Text>"
        ));
        assert_eq!(d.len(), 1, "{name}: {d:?}");
        assert_eq!(d[0].code, "shadowed-name", "{name}");
        assert!(d[0].message.contains(&format!("'{name}'")), "{name}: {d:?}");
        assert!(
            d[0].hint
                .clone()
                .unwrap_or_default()
                .contains("another name")
        );
    }
    // One of two parameters, in a nested lambda.
    assert_eq!(
        codes("<Text>{count(map(local.rows, r => r), (v, data) => v)}</Text>"),
        ["shadowed-name"]
    );
}

/// Given lambdas with ordinary parameter names, when checked, then nothing is reported.
#[test]
fn ordinary_lambda_parameters_pass() {
    assert!(codes("<Text>{count(local.rows, (row, i) => row > i)}</Text>").is_empty());
}

/// Given a lambda body that misspells its own parameter, when checked, then the
/// `unknown-name` error hints the parameter.
#[test]
fn a_misspelt_lambda_parameter_gets_a_hint_with_the_parameter() {
    let d = diags("<Text>{join(map(local.rows, row => rwo + 1), ', ')}</Text>");
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].code, "unknown-name");
    assert!(
        d[0].hint.clone().unwrap_or_default().contains("'row'"),
        "{d:?}"
    );
}

/// Given an action that misspells `event`, when checked, then the hint names `event`; outside
/// an action no such hint is given, since `event` is not readable there.
#[test]
fn a_misspelt_event_in_an_action_gets_a_hint() {
    let d = diags(r#"<TextField label="a" onSubmit={set(local.n, evnt.value)} />"#);
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].code, "unknown-name");
    assert!(
        d[0].hint.clone().unwrap_or_default().contains("'event'"),
        "{d:?}"
    );
    let d = diags("<Text>{evnt}</Text>");
    assert!(
        !d[0].hint.clone().unwrap_or_default().contains("'event'"),
        "{d:?}"
    );
}
