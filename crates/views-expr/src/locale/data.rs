// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every locale the engine has data for.

use super::{Data, data_east as e, data_west as w};

/// Each entry by its tag; a region's entry comes before its language's.
pub(crate) const ALL: &[&Data] = &[
    &w::EN_GB,
    &w::EN_IN,
    &w::EN_CA,
    &w::EN_AU,
    &w::EN,
    &w::DE_CH,
    &w::DE_AT,
    &w::DE,
    &w::FR_CA,
    &w::FR_CH,
    &w::FR,
    &w::ES_MX,
    &w::ES,
    &w::IT,
    &w::PT_PT,
    &w::PT,
    &w::NL,
    &w::SV,
    &e::PL,
    &e::RU,
    &e::TR,
    &e::JA,
    &e::ZH,
    &e::KO,
    &e::HI,
];

/// Regions written like another one.
pub(crate) const ALIASES: &[(&str, &str)] = &[
    ("en-ie", "en-gb"),
    ("en-nz", "en-au"),
    ("en-za", "en-gb"),
    ("es-419", "es-mx"),
    ("es-us", "es-mx"),
    ("de-li", "de-ch"),
    ("fr-be", "fr"),
];
