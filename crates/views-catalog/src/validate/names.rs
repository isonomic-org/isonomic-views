// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The names and functions a formula uses. A name is known when it is a state scope, a loop
//! variable in scope, a lambda parameter bound at that point, or `event` in an action. The
//! innermost binding wins: a lambda parameter hides a loop variable, which hides a scope.

use views_expr::{Expr, FUNCTIONS};
use views_ir::{Diagnostic, Node, Severity};

use super::scope::RESERVED;
use crate::closest;

const ROOTS: [&str; 6] = ["local", "saved", "shared", "data", "request", "host"];

pub(super) fn names_in(
    n: &Node,
    prop: &str,
    e: &Expr,
    vars: &[String],
    event: bool,
    out: &mut Vec<Diagnostic>,
) {
    let mut bound: Vec<String> = vec![];
    walk(e, &mut bound, &mut |kind, name, bound| {
        let (code, what, hint) = match kind {
            Use::Param => {
                if RESERVED.contains(&name) {
                    out.push(
                        Diagnostic::new(
                            "shadowed-name",
                            Severity::Warning,
                            format!(
                                "{prop}: the parameter '{name}' hides {name} inside its lambda"
                            ),
                        )
                        .on(n)
                        .hint("choose another name, such as row"),
                    );
                }
                return;
            }
            Use::Var => {
                if ROOTS.contains(&name)
                    || vars.iter().any(|v| v == name)
                    || bound.iter().any(|b| b == name)
                    || (event && name == "event")
                {
                    return;
                }
                // Innermost first, so a misspelt parameter is offered before a far scope.
                let near = bound
                    .iter()
                    .rev()
                    .map(String::as_str)
                    .chain(vars.iter().rev().map(String::as_str))
                    .chain(ROOTS)
                    .chain(event.then_some("event"));
                ("unknown-name", "name", closest(name, near))
            }
            Use::Call => {
                if !event && matches!(name, "random" | "randomInt" | "shuffle") {
                    out.push(
                        Diagnostic::new(
                            "random-outside-action",
                            Severity::Error,
                            format!("{prop}: {name}() only works in an action"),
                        )
                        .on(n)
                        .hint("draw in an event, as onClick={set(local.roll, randomInt(1, 6))}, and show local.roll"),
                    );
                    return;
                }
                if FUNCTIONS.iter().any(|(f, _, _)| *f == name) {
                    return;
                }
                (
                    "unknown-function",
                    "function",
                    closest(name, FUNCTIONS.iter().map(|f| f.0)),
                )
            }
        };
        let mut d = Diagnostic::new(
            code,
            Severity::Error,
            format!("{prop}: unknown {what} '{name}'"),
        )
        .on(n);
        if let Some(h) = hint {
            d = d.hint(format!("did you mean '{h}'?"));
        }
        out.push(d);
    });
}

enum Use {
    Var,
    Call,
    /// A lambda parameter, as it is bound.
    Param,
}

fn walk(e: &Expr, bound: &mut Vec<String>, f: &mut dyn FnMut(Use, &str, &[String])) {
    match e {
        Expr::Lit(_) => {}
        Expr::Var(v) => f(Use::Var, v, bound),
        Expr::Member(b, _) => walk(b, bound, f),
        Expr::Index(b, i) => {
            walk(b, bound, f);
            walk(i, bound, f);
        }
        Expr::Call(name, args) => {
            f(Use::Call, name, bound);
            args.iter().for_each(|a| walk(a, bound, f));
        }
        Expr::Unary(_, x) => walk(x, bound, f),
        Expr::Binary(_, a, b) => {
            walk(a, bound, f);
            walk(b, bound, f);
        }
        Expr::Cond(c, a, b) => {
            walk(c, bound, f);
            walk(a, bound, f);
            walk(b, bound, f);
        }
        Expr::List(items) => items.iter().for_each(|i| walk(i, bound, f)),
        Expr::Record(fields) => fields.iter().for_each(|(_, v)| walk(v, bound, f)),
        Expr::Lambda(params, body) => {
            params.iter().for_each(|p| f(Use::Param, p, bound));
            let k = bound.len();
            bound.extend(params.iter().cloned());
            walk(body, bound, f);
            bound.truncate(k);
        }
        // Deliberate fallback for a variant a later release may add.
        _ => {}
    }
}
