// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests for icons in the renderer: the drawn icon set and its tokens, the catalog's cover of
//! the library's set, and the icon drawn for a name outside the catalog. Like `live.rs`, this
//! file has its own `main`: the UI platform must be created on the main thread.

mod icon_support;

use std::{collections::HashSet, rc::Rc};

use icon_support::Shown;
use ui::assets::IconName;
use views_catalog::{COMMON_ICONS, PALETTE, icons, is_icon};
use views_gpui::style;
use views_runtime::DenyAll;

/// The theme values a view draws with, read in a headless window.
fn tokens() -> style::Tokens {
    let mut s = Shown::new("<View version=\"0.1\" />", Rc::new(DenyAll));
    s.cx.update(|cx| style::tokens(cx))
}

/// The file name of a library icon (`search` for `icons/search.svg`).
fn file_name(i: IconName) -> String {
    let p = i.path();
    let last = p.rsplit('/').next().unwrap_or_default();
    last.strip_suffix(".svg").unwrap_or(last).to_string()
}

/// given a view with every one of the 151 common icons, each at each size and
/// with a tone, when it is drawn in a headless window, then it draws with no diagnostic.
fn every_common_icon_draws_at_every_size() {
    let body: String = COMMON_ICONS
        .iter()
        .flat_map(|n| {
            ["sm", "md", "lg"]
                .map(|s| format!("<Icon name=\"{n}\" size=\"{s}\" tone=\"info\" label=\"{n}\" />"))
        })
        .collect();
    let mut s = Shown::new(
        &format!("<View version=\"0.1\"><Grid cols={{12}}>{body}</Grid></View>"),
        Rc::new(DenyAll),
    );
    assert_eq!(s.nodes("Icon").len(), COMMON_ICONS.len() * 3);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// given the twelve palette names, when each is mapped to a color, then each
/// gives a theme color, `gray` is the muted text color, and the five chart names are the
/// theme's five chart colors in order.
fn each_palette_name_maps_to_its_theme_color() {
    let t = tokens();
    assert_eq!(PALETTE.len(), 12);
    assert_eq!(style::palette(&t, "gray"), t.muted_foreground);
    assert_eq!(style::palette(&t, "blue"), t.blue);
    for i in 0..5 {
        assert_eq!(
            style::palette(&t, &format!("chart-{}", i + 1)),
            t.chart[i],
            "chart-{}",
            i + 1
        );
    }
    let named: HashSet<String> = ["blue", "green", "red", "yellow", "magenta", "cyan", "gray"]
        .iter()
        .map(|n| format!("{:?}", style::palette(&t, n)))
        .collect();
    assert_eq!(named.len(), 7, "seven distinct named colors");
}

/// given the catalog's icon list, when each name is mapped to a library icon,
/// then every name has one, its file name is the catalog name, and no two names share one.
fn every_catalog_name_draws_its_own_library_icon() {
    let mut seen = HashSet::new();
    for n in icons() {
        let i = style::icon(n).unwrap_or_else(|| panic!("no library icon for {n}"));
        assert_eq!(&file_name(i), n);
        assert!(seen.insert(i), "{n} shares an icon");
    }
    assert_eq!(seen.len(), 2380);
}

/// given the library's icon set, when the names the catalog leaves out are
/// listed, then they are 334: 49 `logo-` marks, the other brand and product marks, and the
/// two icons whose drawing does not match their name (`memory-stick`,
/// `gallery-vertical-end`); and no library name is spelled differently in the catalog.
fn the_names_left_out_are_the_counted_brand_marks() {
    let library: Vec<String> = IconName::ALL.iter().map(|i| file_name(*i)).collect();
    let out: Vec<&String> = library.iter().filter(|n| !is_icon(n)).collect();
    assert_eq!(out.len(), 334);
    assert_eq!(out.iter().filter(|n| n.starts_with("logo-")).count(), 49);
    for n in ["memory-stick", "gallery-vertical-end"] {
        assert!(out.iter().any(|o| *o == n), "{n} is left out");
    }
    assert_eq!(library.len() - out.len(), icons().len());
}

/// given names outside the catalog (a brand mark, a capitalised name, the
/// empty name, a path), when they are mapped, then there is no library icon for them and the
/// fallback is `square`, which is itself a catalog icon.
fn a_name_outside_the_catalog_has_the_square_fallback() {
    let mark = IconName::ALL
        .iter()
        .map(|i| file_name(*i))
        .find(|n| n.starts_with("logo-"))
        .expect("the library has brand marks");
    for n in [mark.as_str(), "Star", "", "icons/star.svg", "star "] {
        assert!(style::icon(n).is_none(), "{n:?}");
    }
    assert_eq!(style::fallback_icon(), IconName::Square);
    assert_eq!(file_name(style::fallback_icon()), "square");
    assert!(is_icon("square"));
}

/// given random text, when it is mapped to an icon, then nothing panics and a
/// library icon comes back exactly when the text is a catalog name.
fn any_text_maps_to_an_icon_only_when_it_is_a_catalog_name() {
    let mut x: u64 = 0x2545_f491_4f6c_dd1d;
    let parts = ["star", "-", "Z", "é", "😀", "\0", "chart", "line", " ", "2"];
    for _ in 0..2000 {
        let mut w = String::new();
        for _ in 0..(x % 5) {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            w.push_str(parts[(x % parts.len() as u64) as usize]);
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        assert_eq!(style::icon(&w).is_some(), is_icon(&w), "{w:?}");
    }
}

fn main() {
    icon_support::run(
        "icons",
        &[
            (
                "every_common_icon_draws_at_every_size",
                every_common_icon_draws_at_every_size,
            ),
            (
                "each_palette_name_maps_to_its_theme_color",
                each_palette_name_maps_to_its_theme_color,
            ),
            (
                "every_catalog_name_draws_its_own_library_icon",
                every_catalog_name_draws_its_own_library_icon,
            ),
            (
                "the_names_left_out_are_the_counted_brand_marks",
                the_names_left_out_are_the_counted_brand_marks,
            ),
            (
                "a_name_outside_the_catalog_has_the_square_fallback",
                a_name_outside_the_catalog_has_the_square_fallback,
            ),
            (
                "any_text_maps_to_an_icon_only_when_it_is_a_catalog_name",
                any_text_maps_to_an_icon_only_when_it_is_a_catalog_name,
            ),
        ],
    );
}
