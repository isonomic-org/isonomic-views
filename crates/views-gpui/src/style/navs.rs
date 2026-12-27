// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The icons and sizes of `Steps`, `Breadcrumb`, `Tree`, `Facts` and `Sources`. This file
//! reads no theme of its own.

use ui::{DefiniteLength, Pixels, assets::IconName, relative};

use super::{UNIT, fallback_icon, icon, size};

/// The mark of a done step and of a step that failed.
pub fn step_marks() -> (IconName, IconName) {
    (
        icon("check").unwrap_or_else(fallback_icon),
        icon("close").unwrap_or_else(fallback_icon),
    )
}

/// The widest a breadcrumb item draws before its text ends in an ellipsis.
pub fn crumb_width() -> Pixels {
    size(48)
}

/// The arrow of a tree row that opens and of one that is open.
pub fn tree_arrow(open: bool) -> IconName {
    icon(if open {
        "chevron-down"
    } else {
        "chevron-right"
    })
    .unwrap_or_else(fallback_icon)
}

/// How far each level of a tree is set in.
pub fn tree_indent() -> Pixels {
    size(4)
}

/// The height of a tree row, and the most rows a tree shows before it scrolls.
pub fn tree_row() -> Pixels {
    size(8)
}
pub const TREE_ROWS: usize = 12;

/// The mark of a row chosen in a tree that takes several.
pub fn tree_chosen() -> IconName {
    icon("check").unwrap_or_else(fallback_icon)
}

/// The share of the width the labels of `Facts` take.
pub fn fact_labels() -> DefiniteLength {
    relative(0.35)
}

/// The room between two rows of `Facts`, compact and spacious.
pub fn fact_gap(spacious: bool) -> Pixels {
    ui::px(if spacious { UNIT * 3. } else { UNIT })
}
