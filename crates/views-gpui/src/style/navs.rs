// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sizes of `Steps`, `Breadcrumb`, `Tree`, `Facts` and `Sources`. This file
//! reads no theme of its own.

use ui::{DefiniteLength, Pixels, relative};

use super::{UNIT, size};

/// The widest a breadcrumb item draws before its text ends in an ellipsis.
pub fn crumb_width() -> Pixels {
    size(48)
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

/// The share of the width the labels of `Facts` take.
pub fn fact_labels() -> DefiniteLength {
    relative(0.35)
}

/// The room between two rows of `Facts`, compact and spacious.
pub fn fact_gap(spacious: bool) -> Pixels {
    ui::px(if spacious { UNIT * 3. } else { UNIT })
}
