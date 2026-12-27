// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The commands `Math` knows that stand for one symbol, with how each is spaced and read
//! out.

/// How a symbol is spaced: as a letter, an operator between two terms, a relation, an
/// opening or closing bracket, punctuation, or a large operator such as a sum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Class {
    Ord,
    Bin,
    Rel,
    Open,
    Close,
    Punct,
    Big,
}

/// A symbol command: its name, the text drawn, its class and its spoken words.
pub(crate) struct Symbol {
    pub name: &'static str,
    pub text: &'static str,
    pub class: Class,
    pub spoken: &'static str,
}

const fn s(name: &'static str, text: &'static str, class: Class, spoken: &'static str) -> Symbol {
    Symbol {
        name,
        text,
        class,
        spoken,
    }
}

use Class::*;

pub(crate) static SYMBOLS: &[Symbol] = &[
    s("alpha", "α", Ord, "alpha"),
    s("beta", "β", Ord, "beta"),
    s("gamma", "γ", Ord, "gamma"),
    s("delta", "δ", Ord, "delta"),
    s("epsilon", "ϵ", Ord, "epsilon"),
    s("varepsilon", "ε", Ord, "epsilon"),
    s("zeta", "ζ", Ord, "zeta"),
    s("eta", "η", Ord, "eta"),
    s("theta", "θ", Ord, "theta"),
    s("iota", "ι", Ord, "iota"),
    s("kappa", "κ", Ord, "kappa"),
    s("lambda", "λ", Ord, "lambda"),
    s("mu", "μ", Ord, "mu"),
    s("nu", "ν", Ord, "nu"),
    s("xi", "ξ", Ord, "xi"),
    s("pi", "π", Ord, "pi"),
    s("rho", "ρ", Ord, "rho"),
    s("sigma", "σ", Ord, "sigma"),
    s("tau", "τ", Ord, "tau"),
    s("phi", "ϕ", Ord, "phi"),
    s("varphi", "φ", Ord, "phi"),
    s("chi", "χ", Ord, "chi"),
    s("psi", "ψ", Ord, "psi"),
    s("omega", "ω", Ord, "omega"),
    s("Gamma", "Γ", Ord, "capital gamma"),
    s("Delta", "Δ", Ord, "capital delta"),
    s("Theta", "Θ", Ord, "capital theta"),
    s("Lambda", "Λ", Ord, "capital lambda"),
    s("Xi", "Ξ", Ord, "capital xi"),
    s("Pi", "Π", Ord, "capital pi"),
    s("Sigma", "Σ", Ord, "capital sigma"),
    s("Phi", "Φ", Ord, "capital phi"),
    s("Psi", "Ψ", Ord, "capital psi"),
    s("Omega", "Ω", Ord, "capital omega"),
    s("infty", "∞", Ord, "infinity"),
    s("partial", "∂", Ord, "partial"),
    s("nabla", "∇", Ord, "nabla"),
    s("ell", "ℓ", Ord, "ell"),
    s("hbar", "ℏ", Ord, "h bar"),
    s("emptyset", "∅", Ord, "empty set"),
    s("forall", "∀", Ord, "for all"),
    s("exists", "∃", Ord, "there exists"),
    s("neg", "¬", Ord, "not"),
    s("prime", "′", Ord, "prime"),
    s("degree", "°", Ord, "degrees"),
    s("ldots", "…", Ord, "dot dot dot"),
    s("cdots", "⋯", Ord, "dot dot dot"),
    s("dots", "…", Ord, "dot dot dot"),
    s("times", "×", Bin, "times"),
    s("cdot", "⋅", Bin, "times"),
    s("div", "÷", Bin, "divided by"),
    s("pm", "±", Bin, "plus or minus"),
    s("mp", "∓", Bin, "minus or plus"),
    s("cup", "∪", Bin, "union"),
    s("cap", "∩", Bin, "intersection"),
    s("setminus", "∖", Bin, "minus"),
    s("circ", "∘", Bin, "composed with"),
    s("oplus", "⊕", Bin, "direct sum"),
    s("otimes", "⊗", Bin, "tensor"),
    s("wedge", "∧", Bin, "and"),
    s("land", "∧", Bin, "and"),
    s("vee", "∨", Bin, "or"),
    s("lor", "∨", Bin, "or"),
    s("le", "≤", Rel, "is less than or equal to"),
    s("leq", "≤", Rel, "is less than or equal to"),
    s("ge", "≥", Rel, "is greater than or equal to"),
    s("geq", "≥", Rel, "is greater than or equal to"),
    s("ne", "≠", Rel, "is not equal to"),
    s("neq", "≠", Rel, "is not equal to"),
    s("approx", "≈", Rel, "is approximately"),
    s("sim", "∼", Rel, "is similar to"),
    s("simeq", "≃", Rel, "is similar to"),
    s("equiv", "≡", Rel, "is equivalent to"),
    s("propto", "∝", Rel, "is proportional to"),
    s("ll", "≪", Rel, "is much less than"),
    s("gg", "≫", Rel, "is much greater than"),
    s("in", "∈", Rel, "is in"),
    s("notin", "∉", Rel, "is not in"),
    s("ni", "∋", Rel, "contains"),
    s("subset", "⊂", Rel, "is a subset of"),
    s("subseteq", "⊆", Rel, "is a subset of or equal to"),
    s("supset", "⊃", Rel, "is a superset of"),
    s("supseteq", "⊇", Rel, "is a superset of or equal to"),
    s("to", "→", Rel, "to"),
    s("rightarrow", "→", Rel, "goes to"),
    s("leftarrow", "←", Rel, "comes from"),
    s("gets", "←", Rel, "gets"),
    s("Rightarrow", "⇒", Rel, "implies"),
    s("implies", "⇒", Rel, "implies"),
    s("Leftarrow", "⇐", Rel, "is implied by"),
    s("Leftrightarrow", "⇔", Rel, "if and only if"),
    s("iff", "⇔", Rel, "if and only if"),
    s("leftrightarrow", "↔", Rel, "goes both ways"),
    s("mapsto", "↦", Rel, "maps to"),
    s("perp", "⊥", Rel, "is perpendicular to"),
    s("parallel", "∥", Rel, "is parallel to"),
    s("mid", "∣", Rel, "divides"),
    s("sum", "∑", Big, "the sum"),
    s("prod", "∏", Big, "the product"),
    s("coprod", "∐", Big, "the coproduct"),
    s("int", "∫", Big, "the integral"),
    s("iint", "∬", Big, "the double integral"),
    s("oint", "∮", Big, "the contour integral"),
    s("bigcup", "⋃", Big, "the union"),
    s("bigcap", "⋂", Big, "the intersection"),
    s("langle", "⟨", Open, "open angle"),
    s("rangle", "⟩", Close, "close angle"),
    s("lfloor", "⌊", Open, "floor of"),
    s("rfloor", "⌋", Close, "end floor"),
    s("lceil", "⌈", Open, "ceiling of"),
    s("rceil", "⌉", Close, "end ceiling"),
    s("{", "{", Open, "open brace"),
    s("}", "}", Close, "close brace"),
    s("|", "‖", Ord, "norm"),
    s("%", "%", Ord, "percent"),
    s("$", "$", Ord, "dollars"),
    s("#", "#", Ord, "number"),
    s("&", "&", Ord, "and"),
    s("_", "_", Ord, "underscore"),
];

/// Names set upright as words, such as `\sin`; `lim`, `max` and the like take limits
/// below in display form.
pub(crate) static FUNCTIONS: &[&str] = &[
    "sin", "cos", "tan", "cot", "sec", "csc", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh",
    "log", "ln", "lg", "exp", "det", "dim", "ker", "deg", "gcd", "arg", "Pr", "lim", "max", "min",
    "sup", "inf", "liminf", "limsup",
];

/// Functions whose scripts go below and above in display form.
pub(crate) fn takes_limits(name: &str) -> bool {
    matches!(
        name,
        "lim" | "max" | "min" | "sup" | "inf" | "liminf" | "limsup" | "det" | "gcd" | "Pr"
    )
}

/// Spaces: the command and its width in em.
pub(crate) fn space(name: &str) -> Option<f64> {
    Some(match name {
        "," | "thinspace" => 3.0 / 18.0,
        ":" | ">" | "medspace" => 4.0 / 18.0,
        ";" | "thickspace" => 5.0 / 18.0,
        "!" | "negthinspace" => -3.0 / 18.0,
        " " => 0.25,
        "quad" => 1.0,
        "qquad" => 2.0,
        _ => return None,
    })
}

pub(crate) fn symbol(name: &str) -> Option<&'static Symbol> {
    SYMBOLS.iter().find(|s| s.name == name)
}

/// The class of a plain character.
pub(crate) fn char_class(c: char) -> Class {
    match c {
        '+' | '-' | '*' | '/' | '−' | '×' | '·' => match c {
            '/' => Ord,
            _ => Bin,
        },
        '=' | '<' | '>' | ':' => Rel,
        '(' | '[' => Open,
        ')' | ']' => Close,
        ',' | ';' => Punct,
        _ => Ord,
    }
}

/// How a plain character is read out.
pub(crate) fn char_spoken(c: char) -> Option<&'static str> {
    Some(match c {
        '+' => "plus",
        '-' | '−' => "minus",
        '*' => "times",
        '/' => "over",
        '=' => "equals",
        '<' => "is less than",
        '>' => "is greater than",
        '(' => "open paren",
        ')' => "close paren",
        '[' => "open bracket",
        ']' => "close bracket",
        '|' => "bar",
        '!' => "factorial",
        '\'' => "prime",
        ',' => "comma",
        _ => return None,
    })
}
