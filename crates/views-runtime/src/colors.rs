// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The palette colors a view may name, and which of them a `ColorPicker` offers and holds.

use views_expr::Value;

/// Named palette colors (charts, icons, badges).
pub const PALETTE: &[&str] = &[
    "blue", "green", "red", "yellow", "magenta", "cyan", "gray", "chart-1", "chart-2", "chart-3",
    "chart-4", "chart-5",
];

/// The palette colors a `ColorPicker` offers when it names none.
pub const PICKER_COLORS: &[&str] = &["blue", "green", "red", "yellow", "magenta", "cyan", "gray"];

/// The palette names a `colors` prop offers, in its order, each once. A name outside the
/// palette is left out; no list offers the default colors.
pub fn offered_colors(colors: &Value) -> Vec<&'static str> {
    let Some(list) = colors.as_list() else {
        return PICKER_COLORS.to_vec();
    };
    let mut out: Vec<&'static str> = Vec::new();
    for item in list {
        let name = item.to_text();
        if let Some(p) = PALETTE.iter().find(|p| **p == name.trim())
            && !out.contains(p)
        {
            out.push(p);
        }
    }
    out
}

/// The offered color a `ColorPicker` holds with the value `v`, if it holds one. Anything
/// else, also a raw color or a palette name it does not offer, is no color.
pub fn picked_color(v: &Value, colors: &Value) -> Option<&'static str> {
    let cur = v.as_str()?;
    offered_colors(colors)
        .into_iter()
        .find(|n| *n == cur.trim())
}
