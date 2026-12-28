// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The short form of the authoring guide, for a model with little room: every rule, component,
//! prop, function, action, class pattern, token and diagnostic code of the long form, without
//! the descriptions, the icon list and the examples. It stays under [`SHORT_GUIDE_BUDGET`]
//! bytes, and the long form with its examples under [`GUIDE_BUDGET`]; tests hold both.

use std::fmt::Write as _;

use crate::{
    COMPONENTS, Category, Type, UNIVERSAL, VERSION, classes::PATTERNS, guide, icons, tokens,
};

/// Most bytes of the short form.
pub const SHORT_GUIDE_BUDGET: usize = 24 * 1024;
/// Most bytes of the long form with the corpus examples it is generated with.
pub const GUIDE_BUDGET: usize = 120 * 1024;

/// The short form of [`crate::authoring_guide`]: names and rules, no prose or examples.
pub fn authoring_guide_short() -> String {
    let mut g = String::new();
    let _ = writeln!(
        g,
        "ISONOMIC VIEWS: SHORT AUTHORING GUIDE (catalog {VERSION})"
    );
    let _ = writeln!(
        g,
        "Generated from the catalog. The long guide has each prop's meaning and examples.\n"
    );
    g.push_str(guide::RULES);
    g.push_str("\nCOMPONENTS (prop:type, * required, = literal only)\n");
    for cat in [
        Category::Layout,
        Category::Text,
        Category::Input,
        Category::Display,
        Category::Control,
    ] {
        let _ = writeln!(g, "## {}", cat.name());
        for c in COMPONENTS.iter().filter(|c| c.category == cat) {
            let props: Vec<String> = (c.props.iter())
                .map(|p| {
                    let mark = match (p.required, p.literal_only) {
                        (true, _) => "*",
                        (false, true) => "=",
                        _ => "",
                    };
                    let ty = match p.ty {
                        Type::Tone => "tone".to_string(),
                        ty => short_type(&ty.describe()),
                    };
                    format!("{}{mark}:{ty}", p.name)
                })
                .collect();
            let inside = c.parent.map(|p| format!(" in <{p}>")).unwrap_or_default();
            let _ = writeln!(g, "<{}>{inside} {}", c.tag, props.join(" "));
        }
    }
    let universal: Vec<&str> = UNIVERSAL.iter().map(|p| p.name).collect();
    let _ = writeln!(g, "Every element: {}", universal.join(" "));
    let sigs = |list: &[(&str, &str, &str)]| -> String {
        list.iter().map(|f| f.1).collect::<Vec<_>>().join("; ")
    };
    let _ = writeln!(g, "\nFUNCTIONS {}", sigs(views_expr::FUNCTIONS));
    let _ = writeln!(g, "\nACTIONS {}", sigs(views_runtime::ACTIONS));
    let pats: Vec<&str> = PATTERNS.iter().map(|p| p.0).collect();
    let _ = writeln!(g, "\nCLASS UTILITIES {}", pats.join(" "));
    let _ = writeln!(g, "\nTONES   {}", tokens::TONES.join(" "));
    let _ = writeln!(g, "PALETTE {}", tokens::PALETTE.join(" "));
    let _ = writeln!(
        g,
        "ICONS   {} names, lower case with hyphens (chart-line, trash-can); a wrong one gets the nearest.",
        icons::icons().len()
    );
    g.push_str(guide::LIMITS);
    let codes: Vec<&str> = views_ir::CODES.iter().map(|c| c.0).collect();
    let _ = writeln!(g, "\nDIAGNOSTIC CODES {}", codes.join(" "));
    g
}

/// A type as the short form writes it: its first words, up to a colon or a parenthesis.
fn short_type(described: &str) -> String {
    let cut = described
        .find([':', '('])
        .map_or(described, |i| described[..i].trim_end());
    cut.replace(" | ", "|").replace(' ', "-")
}
