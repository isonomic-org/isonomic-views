// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `form` is a name inside a `Form` only, and never a path an action writes; a `Checkbox`
//! takes `indeterminate`.

use views_catalog::{check, component};

fn codes(src: &str) -> Vec<String> {
    check(src).diagnostics.into_iter().map(|d| d.code).collect()
}

fn view(body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ s: \"\", ok: false }}}}>{body}</View>")
}

#[test]
fn form_is_a_name_inside_a_form_only() {
    let inside = view(
        "<Form><TextField bind={local.s} required /><Text>{form.valid}</Text>\
         <Button type=\"submit\" disabled={!form.dirty || len(form.errors) > 0}>Go</Button></Form>",
    );
    assert_eq!(codes(&inside), Vec::<String>::new());
    let outside = view("<Text>{form.valid}</Text>");
    assert_eq!(codes(&outside), ["unknown-name"]);
}

#[test]
fn an_action_cannot_write_form() {
    let src = view("<Form><Button onClick={set(form.valid, true)}>Go</Button></Form>");
    assert!(
        codes(&src).contains(&"bad-action".to_string()),
        "{:?}",
        codes(&src)
    );
}

#[test]
fn a_checkbox_takes_indeterminate() {
    assert!(component("Checkbox").is_some_and(|c| c.prop("indeterminate").is_some()));
    let src = view("<Checkbox bind={local.ok} indeterminate={local.s != \"\"} label=\"All\" />");
    assert_eq!(codes(&src), Vec::<String>::new());
}
