// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where a form and its buttons may stand.

use views_ir::{Diagnostic, Doc, Node, Severity};

/// Whether `n` stands in a form. A `Dialog`, `Popover` or `Menu` is a surface of its own:
/// what is inside one does not belong to a form around it.
fn in_form(doc: &Doc, n: &Node) -> bool {
    let mut at = n.parent;
    while let Some(p) = at.and_then(|id| doc.nodes.get(&id)) {
        match p.tag.as_str() {
            "Form" => return true,
            "Dialog" | "Sheet" | "Popover" | "Menu" => return false,
            _ => at = p.parent,
        }
    }
    false
}

/// A form inside a form is reported, and so is a submit or reset button outside any form,
/// which would do nothing.
pub(super) fn check(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    if n.tag == "Form" && in_form(doc, n) {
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
    if n.tag == "Button" && (kind == "submit" || kind == "reset") && !in_form(doc, n) {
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
