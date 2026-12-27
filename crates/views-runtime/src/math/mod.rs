// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Formulas for `Math`: a documented subset of TeX is read into a tree, placed with the
//! widths the renderer measures, and read out in words. See `docs/spec/renderer-math.md`.

mod layout;
mod parse;
mod spoken;
mod symbols;

pub use layout::{Item, MathBox, Measure, RULE, layout_math};
pub use parse::{Atom, Formula, MAX_TEX, parse_tex};
pub use spoken::spoken;
pub use symbols::Class;

/// The commands `Math` knows, for the authoring guide and the spec.
pub fn commands() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = symbols::SYMBOLS.iter().map(|s| s.name).collect();
    v.extend(symbols::FUNCTIONS);
    v.extend([
        "frac", "dfrac", "tfrac", "sqrt", "text", "mathbf", "mathrm", "overline", "bar", "hat",
        "tilde", "vec", "dot", "left", "right", "quad", "qquad",
    ]);
    v
}
