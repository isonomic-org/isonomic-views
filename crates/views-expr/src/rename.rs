// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Putting other source in place of the free names of a formula, for templates: a parameter
//! name read in a template's formula is replaced by the formula given where the template is
//! used.

use crate::lexer::{Tok, lex};

/// `src` with each free name that `with` maps replaced by what it gives. A name is free where
/// it is read as a value: not after `.`, not called as a function, not a record key, and not
/// a lambda's parameter (a name a lambda takes is left alone everywhere in `src`). `None` when
/// `src` does not lex; the caller keeps it as it is, and the formula reports its own error.
pub fn rename_free(src: &str, with: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let toks = lex(src).ok()?;
    let punct = |i: usize, p: &str| {
        toks.get(i)
            .is_some_and(|t| matches!(&t.tok, Tok::Punct(q) if *q == p))
    };
    let mut taken = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        if let Tok::Ident(name) = &t.tok
            && lambda_param(&toks, i)
        {
            taken.push(name.clone());
        }
    }
    let mut open: Vec<&str> = Vec::new();
    let mut out = String::with_capacity(src.len());
    let mut at = 0;
    for (i, t) in toks.iter().enumerate() {
        match &t.tok {
            Tok::Punct(p @ ("(" | "[" | "{")) => open.push(p),
            Tok::Punct(")" | "]" | "}") => {
                open.pop();
            }
            Tok::Ident(name) => {
                let after_dot = i > 0 && punct(i - 1, ".");
                let called = punct(i + 1, "(");
                let key = punct(i + 1, ":")
                    && open.last() == Some(&"{")
                    && (i == 0 || punct(i - 1, "{") || punct(i - 1, ","));
                if after_dot || called || key || taken.contains(name) {
                    continue;
                }
                if let Some(to) = with(name) {
                    out.push_str(&src[at..t.start]);
                    out.push_str(&to);
                    at = t.end;
                }
            }
            _ => {}
        }
    }
    out.push_str(&src[at..]);
    Some(out)
}

/// Whether the name at `i` is a lambda's parameter: `x => …` or one of `(a, b) => …`.
fn lambda_param(toks: &[crate::lexer::Token], i: usize) -> bool {
    let is = |j: usize, p: &str| {
        toks.get(j)
            .is_some_and(|t| matches!(&t.tok, Tok::Punct(q) if *q == p))
    };
    if is(i + 1, "=>") {
        return true;
    }
    // Inside a parenthesised list of names that `=>` follows.
    let mut j = i + 1;
    while j < toks.len() {
        match &toks[j].tok {
            Tok::Ident(_) | Tok::Punct(",") => j += 1,
            Tok::Punct(")") => return is(j + 1, "=>") && opens_names(toks, i),
            _ => return false,
        }
    }
    false
}

/// Whether the names before `i` back to a `(` are only names and commas.
fn opens_names(toks: &[crate::lexer::Token], i: usize) -> bool {
    let mut j = i;
    while j > 0 {
        j -= 1;
        match &toks[j].tok {
            Tok::Ident(_) | Tok::Punct(",") => {}
            Tok::Punct("(") => return true,
            _ => return false,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(src: &str) -> String {
        rename_free(src, &|n| {
            (n == "value").then(|| "(local.x + 1)".to_string())
        })
        .unwrap()
    }

    #[test]
    fn free_names_are_replaced() {
        assert_eq!(r("value * 2"), "(local.x + 1) * 2");
        assert_eq!(
            r("format(value, \"value\")"),
            "format((local.x + 1), \"value\")"
        );
    }

    #[test]
    fn members_calls_keys_and_lambda_names_are_kept() {
        assert_eq!(r("row.value"), "row.value");
        assert_eq!(r("value(1)"), "value(1)");
        assert_eq!(r("{value: 1}"), "{value: 1}");
        assert_eq!(r("a ? value : 0"), "a ? (local.x + 1) : 0");
        assert_eq!(
            r("map(xs, value => value * 2)"),
            "map(xs, value => value * 2)"
        );
        assert_eq!(
            r("map(xs, (i, value) => value)"),
            "map(xs, (i, value) => value)"
        );
    }

    #[test]
    fn source_that_does_not_lex_is_left_to_report_itself() {
        assert_eq!(rename_free("\"open", &|_| Some("x".into())), None);
    }
}
