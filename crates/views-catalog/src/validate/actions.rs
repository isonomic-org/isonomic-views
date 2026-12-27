// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks on the action list of an event prop.

use views_expr::{Expr, Value};
use views_ir::{Diagnostic, Node, Severity};
use views_runtime::{ACTIONS, TargetKind, Tone, action_arity, target_kind};

use super::{closest, names_in};

/// Fewest and most arguments each action takes; the runtime refuses the same counts.
fn arity(name: &str) -> (usize, usize) {
    action_arity(name).unwrap_or((0, usize::MAX))
}

fn bad(n: &Node, message: String) -> Diagnostic {
    Diagnostic::new("bad-action", Severity::Error, message).on(n)
}

pub(super) fn check(n: &Node, prop: &str, src: &str, vars: &[String], out: &mut Vec<Diagnostic>) {
    let seq = match views_expr::parse_seq(src) {
        Ok(s) => s,
        Err(e) => {
            out.push(
                Diagnostic::new(
                    "expr-syntax",
                    Severity::Error,
                    format!("{prop}: {}", e.message),
                )
                .on(n),
            );
            return;
        }
    };
    // The actions in the branches of an `if` are checked as if they stood in its place.
    let mut flat = Vec::new();
    spread(n, prop, &seq, vars, out, &mut flat);
    let seq = flat;
    let names = || ACTIONS.iter().map(|a| a.0);
    for (i, call) in seq.iter().enumerate() {
        let Expr::Call(name, args) = call else {
            out.push(bad(
                n,
                format!("{prop}: each action must be a call like set(local.x, 1)"),
            ));
            continue;
        };
        let Some(sig) = ACTIONS.iter().find(|a| a.0 == name).map(|a| a.1) else {
            let mut d = bad(n, format!("{prop}: '{name}' is not an action"));
            if let Some(s) = closest(name, names()) {
                d = d.hint(format!("did you mean {s}()?"));
            }
            out.push(d);
            continue;
        };
        let (least, most) = arity(name);
        if args.len() < least || args.len() > most {
            out.push(bad(n, format!("{prop}: {name}() takes {}", count(least, most))).hint(sig));
        }
        let path_arg = match (name.as_str(), args.len()) {
            ("set" | "toggle" | "increment" | "append" | "insertAt" | "remove" | "reset", n)
                if n > 0 =>
            {
                Some(&args[0])
            }
            ("query", 2) => Some(&args[1]),
            ("query" | "call", 3) => Some(&args[2]),
            _ => None,
        };
        if let Some(a) = path_arg {
            let root = a.as_path().and_then(|p| p.first().cloned());
            if !root.is_some_and(|r| {
                matches!(r.as_str(), "local" | "saved" | "shared")
                    || (r != super::scope::FORM && vars.contains(&r))
            }) {
                out.push(bad(
                    n,
                    format!("{prop}: {name}() needs a local.* or shared.* path"),
                ));
            }
        }
        let tone = match (name.as_str(), args.as_slice()) {
            ("notify", [_, t]) => Some(t),
            ("confirm", [Expr::Record(fields)]) => {
                for (key, _) in fields {
                    if !ASK_FIELDS.contains(&key.as_str()) {
                        let mut d = Diagnostic::new(
                            "bad-value",
                            Severity::Warning,
                            format!("{prop}: confirm() has no '{key}'; it is ignored"),
                        )
                        .on(n);
                        if let Some(s) = closest(key, ASK_FIELDS.iter().copied()) {
                            d = d.hint(format!("did you mean '{s}'?"));
                        }
                        out.push(d);
                    }
                }
                fields.iter().find(|f| f.0 == "tone").map(|f| &f.1)
            }
            _ => None,
        };
        if let Some(Expr::Lit(Value::Str(t))) = tone
            && !Tone::NAMES.contains(&&**t)
        {
            let mut d = Diagnostic::new(
                "bad-value",
                Severity::Error,
                format!("{prop}: {name}() has no tone \"{t}\""),
            )
            .on(n);
            d = d.hint(match closest(t, Tone::NAMES.iter().copied()) {
                Some(s) => format!("did you mean \"{s}\"?"),
                None => format!("use one of {}", Tone::NAMES.join(", ")),
            });
            out.push(d);
        }
        if let ("open", [Expr::Lit(Value::Str(t))]) = (name.as_str(), args.as_slice())
            && !t.trim().is_empty()
            && target_kind(t) == TargetKind::Other
        {
            out.push(
                Diagnostic::new(
                    "bad-value",
                    Severity::Warning,
                    format!(
                        "{prop}: open(\"{t}\") is not a document, a record or an address; \
                         the host refuses it"
                    ),
                )
                .on(n)
                .hint("write doc:<id>, <source>:<id> or an http, https or mailto address"),
            );
        }
        // Nobody pressed anything when a view loads, so the runtime refuses these there.
        let asked = seq[..i]
            .iter()
            .any(|c| matches!(c, Expr::Call(n, _) if n == "confirm"));
        let alone = prop == views_runtime::ON_LOAD
            || prop == views_runtime::ON_HOVER
            || (prop == "onTick" && n.is("Timer"))
            || (prop == views_runtime::ON_CHANGE && n.is(views_runtime::WATCH));
        if alone && matches!(name.as_str(), "call" | "open") && !asked {
            out.push(
                bad(
                    n,
                    format!("{prop}: {name}() cannot run before the reader has pressed anything"),
                )
                .hint("put confirm(...) before it, or move it to a button"),
            );
        }
        if alone && name == "focus" {
            out.push(
                bad(
                    n,
                    format!(
                        "{prop}: focus() only moves the focus after the reader pressed something"
                    ),
                )
                .hint("move it to a button's onClick"),
            );
        }
        if !views_runtime::PRESSES.contains(&prop)
            && matches!(name.as_str(), "copy" | "download" | "print" | "ask")
        {
            out.push(
                bad(
                    n,
                    format!("{prop}: {name}() runs only when the reader presses something"),
                )
                .hint("move it to the onClick of a button"),
            );
        }
        if name == "confirm" && i + 1 == seq.len() {
            out.push(
                Diagnostic::new(
                    "bad-action",
                    Severity::Warning,
                    format!("{prop}: nothing follows confirm(), so the answer changes nothing"),
                )
                .on(n)
                .hint("put the actions that need the reader's agreement after it"),
            );
        }
        for a in args {
            names_in(n, prop, a, vars, true, out);
        }
    }
}

/// The calls of `seq`, with each `if` replaced by the actions of both its branches; its
/// condition is checked as an expression.
fn spread(
    n: &Node,
    prop: &str,
    seq: &[Expr],
    vars: &[String],
    out: &mut Vec<Diagnostic>,
    flat: &mut Vec<Expr>,
) {
    for call in seq {
        let Expr::Call(name, args) = call else {
            flat.push(call.clone());
            continue;
        };
        if name != "if" {
            flat.push(call.clone());
            continue;
        }
        let (least, most) = arity(name);
        if args.len() < least || args.len() > most {
            out.push(
                bad(n, format!("{prop}: if() takes {}", count(least, most)))
                    .hint("if(cond, then, else?)"),
            );
        }
        let Some((cond, branches)) = args.split_first() else {
            continue;
        };
        names_in(n, prop, cond, vars, true, out);
        for b in branches {
            match b {
                Expr::List(items) => spread(n, prop, items, vars, out, flat),
                one => spread(n, prop, std::slice::from_ref(one), vars, out, flat),
            }
        }
    }
}

const ASK_FIELDS: [&str; 5] = ["title", "text", "ok", "cancel", "tone"];

fn count(least: usize, most: usize) -> String {
    let s = |n: usize| if n == 1 { "" } else { "s" };
    if least == most {
        format!("{least} argument{}", s(least))
    } else {
        format!("{least} to {most} arguments")
    }
}
