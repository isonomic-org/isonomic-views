// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where a form and its buttons may stand.

use views_ir::{Diagnostic, Doc, Node, Severity};

/// A form inside a form is reported, and so is a submit or reset button outside any form,
/// which would do nothing.
pub(super) fn check(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    if n.tag == "Form" && super::inside(doc, n, "Form") {
        out.push(
            Diagnostic::new(
                "misplaced",
                Severity::Error,
                "<Form> cannot be inside another <Form>",
            )
            .on(n),
        );
    }
    let kind = n.prop("type").unwrap_or("button");
    if n.tag == "Button" && (kind == "submit" || kind == "reset") && !super::inside(doc, n, "Form")
    {
        out.push(
            Diagnostic::new(
                "misplaced",
                Severity::Warning,
                format!("a {kind} button does nothing outside a <Form>"),
            )
            .on(n)
            .hint("put the Button inside the Form, or give it an onClick"),
        );
    }
}
