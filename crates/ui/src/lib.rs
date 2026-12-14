// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The component library, re-exported. Every other crate in this repository reaches the UI
//! framework through this crate and nothing else.

pub use isonomic_ui::*;

/// The library's extra components.
pub use isonomic_ui_extra as extra;
