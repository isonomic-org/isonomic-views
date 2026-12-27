// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! How a formula is read out, for screen readers.

use super::parse::Atom;

/// The formula in words, as a screen reader says it.
pub fn spoken(atoms: &[Atom]) -> String {
    let mut out = String::new();
    words(atoms, &mut out);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn push(out: &mut String, w: &str) {
    if !w.is_empty() {
        out.push(' ');
        out.push_str(w);
    }
}

fn words(atoms: &[Atom], out: &mut String) {
    for a in atoms {
        word(a, out);
    }
}

fn plain(a: &Atom) -> Option<String> {
    match a {
        Atom::Sym { spoken, .. } => Some(spoken.clone()),
        Atom::Group(v) if v.len() == 1 => plain(&v[0]),
        _ => None,
    }
}

fn delimiter(d: &str, open: bool) -> &'static str {
    match (d, open) {
        ("", _) => "",
        ("(", _) => {
            if open {
                "open paren"
            } else {
                "close paren"
            }
        }
        ("[", _) | ("]", _) => {
            if open {
                "open bracket"
            } else {
                "close bracket"
            }
        }
        ("{", _) | ("}", _) => {
            if open {
                "open brace"
            } else {
                "close brace"
            }
        }
        ("|", _) => {
            if open {
                "absolute value of"
            } else {
                "end absolute value"
            }
        }
        ("‖", _) => {
            if open {
                "norm of"
            } else {
                "end norm"
            }
        }
        ("⟨", _) | ("⟩", _) => {
            if open {
                "open angle"
            } else {
                "close angle"
            }
        }
        _ => {
            if open {
                "open"
            } else {
                "close"
            }
        }
    }
}

fn word(a: &Atom, out: &mut String) {
    match a {
        Atom::Sym { spoken, .. } => push(out, spoken),
        Atom::Func { name, .. } => push(out, name),
        Atom::Text(t) | Atom::Source(t) => push(out, t),
        Atom::Space(_) => {}
        Atom::Group(v) => words(v, out),
        Atom::Font { body, .. } => word(body, out),
        Atom::Over { body, mark } => {
            word(body, out);
            push(
                out,
                match mark.as_str() {
                    "‾" => "bar",
                    "^" => "hat",
                    "~" => "tilde",
                    "→" => "vector",
                    _ => "dot",
                },
            );
        }
        Atom::Scripts { base, sup, sub } => {
            let big = matches!(
                &**base,
                Atom::Sym {
                    class: super::Class::Big,
                    ..
                }
            );
            word(base, out);
            if big {
                if let Some(s) = sub {
                    push(out, "from");
                    word(s, out);
                }
                if let Some(s) = sup {
                    push(out, "to");
                    word(s, out);
                }
                push(out, "of");
                return;
            }
            if let Some(s) = sub {
                push(out, "sub");
                word(s, out);
            }
            if let Some(s) = sup {
                match plain(s).as_deref() {
                    Some("2") => push(out, "squared"),
                    Some("3") => push(out, "cubed"),
                    Some("prime") => push(out, "prime"),
                    _ => {
                        push(out, "to the power of");
                        word(s, out);
                        push(out, ",");
                    }
                }
            }
        }
        Atom::Frac(a, b) => match (plain(a), plain(b)) {
            (Some(x), Some(y)) => push(out, &format!("{x} over {y}")),
            _ => {
                push(out, "the fraction");
                word(a, out);
                push(out, "over");
                word(b, out);
                push(out, ", end fraction,");
            }
        },
        Atom::Sqrt { body, index } => {
            match index.as_deref().and_then(plain) {
                Some(n) if n == "3" => push(out, "the cube root of"),
                Some(n) => push(out, &format!("the root of index {n} of")),
                None => push(out, "the square root of"),
            }
            word(body, out);
            push(out, ", end root,");
        }
        Atom::Fenced { open, body, close } => {
            push(out, delimiter(open, true));
            words(body, out);
            push(out, delimiter(close, false));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::parse::parse_tex;
    use super::*;

    fn say(t: &str) -> String {
        spoken(&parse_tex(t).atoms)
    }

    #[test]
    fn reads_common_forms() {
        assert_eq!(
            say("a^2 + b^2 = c^2"),
            "a squared plus b squared equals c squared"
        );
        assert_eq!(say(r"\frac{1}{2}"), "1 over 2");
        assert_eq!(say(r"\sqrt{x}"), "the square root of x , end root,");
        assert_eq!(
            say(r"\sum_{i=1}^{n} i"),
            "the sum from i equals 1 to n of i"
        );
        assert_eq!(
            say(r"x_1 \le \alpha"),
            "x sub 1 is less than or equal to alpha"
        );
    }
}
