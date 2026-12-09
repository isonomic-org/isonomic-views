// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The cases of `tests/e2e.rs`, one file per area.

use crate::e2e_support::Case;

mod data;
mod input;
mod keys;
mod pointer;
mod source;
mod window;

/// Every case, area by area.
pub const AREAS: &[&[Case]] = &[
    pointer::CASES,
    keys::CASES,
    window::CASES,
    input::CASES,
    data::CASES,
    source::CASES,
];
