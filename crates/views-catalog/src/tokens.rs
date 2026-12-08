// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Design tokens a view may name. Arbitrary values are rejected.

/// Semantic tones. The renderer maps each to the design system's colors.
pub const TONES: &[&str] = &["neutral", "info", "success", "warning", "danger", "accent"];

/// Named palette colors (charts, icons, badges).
pub use views_runtime::PALETTE;

/// Spacing steps for gap and padding utilities. Step n is n × the base unit (4 px).
pub const SPACING: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 8, 10, 12];

/// Size steps for width and height utilities, in base units.
pub const SIZES: &[u16] = &[8, 12, 16, 20, 24, 32, 40, 48, 56, 64, 72, 80, 96, 128];

/// Breakpoints of the responsive prefixes: a `md:` class holds when the pane is at least
/// this many pixels wide.
pub const BREAKPOINTS: &[(&str, f32)] = &[("sm", 480.0), ("md", 720.0), ("lg", 1024.0)];

/// Height of a size word used by ScrollArea, Chart and Skeleton.
pub fn size_px(word: &str) -> f32 {
    match word {
        "xs" => 96.0,
        "sm" => 160.0,
        "lg" => 320.0,
        "xl" => 440.0,
        _ => 240.0,
    }
}
