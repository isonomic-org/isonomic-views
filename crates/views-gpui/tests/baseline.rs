// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Comparing shots with approved ones: soft edges drawn a few levels apart by another
//! renderer are not a change, a changed pixel anywhere is, and a run stops when a font the
//! theme draws with is missing. The clock of a shot is fixed.
//!
//! This file has its own `main`: the UI platform must be created on the main thread.

#[cfg(feature = "headless")]
mod shots {
    use image::{Rgba, RgbaImage};
    use views_gpui::baseline::{SAME_SETUP, STRICT, Tolerance, compare};

    fn flat(w: u32, h: u32, level: u8) -> RgbaImage {
        RgbaImage::from_pixel(w, h, Rgba([level, level, level, 255]))
    }

    fn set(img: &mut RgbaImage, x: u32, y: u32, level: u8) {
        img.put_pixel(x, y, Rgba([level, level, level, 255]));
    }

    /// A dark square on a light ground.
    fn square() -> RgbaImage {
        let mut s = flat(16, 16, 240);
        for y in 4..12 {
            for x in 4..12 {
                set(&mut s, x, y, 30);
            }
        }
        s
    }

    pub fn an_equal_shot_passes_and_one_changed_pixel_is_found() {
        let a = square();
        let d = compare(&a, &a.clone(), &STRICT);
        assert_eq!((d.changed_pixels, d.changed), (0, false));
        let mut b = a.clone();
        set(&mut b, 1, 1, 239);
        let d = compare(&a, &b, &STRICT);
        assert_eq!((d.changed_pixels, d.changed), (1, true));
        // One level is within the tolerance of the same setup.
        assert!(!compare(&a, &b, &SAME_SETUP).changed);
    }

    pub fn a_changed_pixel_anywhere_is_found() {
        let mut seed: u64 = 0x0BA5_E11E;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for _ in 0..40 {
            let w = (next() % 30) as u32 + 2;
            let h = (next() % 30) as u32 + 2;
            let a = flat(w, h, 128);
            let mut b = a.clone();
            set(
                &mut b,
                (next() % w as u64) as u32,
                (next() % h as u64) as u32,
                160,
            );
            let d = compare(&a, &b, &SAME_SETUP);
            assert_eq!((d.changed_pixels, d.changed), (1, true), "{w}x{h}");
        }
    }

    pub fn a_shot_of_another_size_is_changed() {
        let d = compare(&flat(10, 10, 0), &flat(10, 11, 0), &SAME_SETUP);
        assert_eq!((d.changed_pixels, d.changed), (110, true));
    }

    pub fn anti_aliased_edges_are_tolerated_and_found_when_strict() {
        let a = square();
        let mut b = a.clone();
        // The square's top and left edges drawn softer, as another renderer does.
        for i in 4..12 {
            set(&mut b, i, 4, 60);
            set(&mut b, 4, i, 60);
        }
        let soft = compare(&a, &b, &SAME_SETUP);
        assert_eq!((soft.changed_pixels, soft.changed), (0, false));
        let strict = compare(&a, &b, &STRICT);
        assert_eq!(strict.changed_pixels, 15);
        // A pixel far off every colour around it is a change even on an edge.
        let mut c = a.clone();
        set(&mut c, 4, 4, 0);
        let d = compare(&a, &c, &SAME_SETUP);
        assert_eq!(d.changed_pixels, 1);
        // A few changed pixels may be allowed.
        let loose = Tolerance {
            max_pixels: 1,
            ..SAME_SETUP
        };
        assert!(!compare(&a, &c, &loose).changed);
    }

    pub fn the_fonts_are_present_and_the_clock_is_fixed() {
        let mut cx = views_gpui::headless::context();
        assert_eq!(
            views_gpui::headless::missing_fonts(&mut cx),
            Vec::<String>::new()
        );
        let host = views_gpui::fixtures::host();
        let t = views_runtime::Host::time(&host).expect("a time");
        assert_eq!(t.seconds, views_gpui::fixtures::SAMPLE_TIME);
    }

    pub const TESTS: &[(&str, fn())] = &[
        (
            "an_equal_shot_passes_and_one_changed_pixel_is_found",
            an_equal_shot_passes_and_one_changed_pixel_is_found,
        ),
        (
            "a_changed_pixel_anywhere_is_found",
            a_changed_pixel_anywhere_is_found,
        ),
        (
            "a_shot_of_another_size_is_changed",
            a_shot_of_another_size_is_changed,
        ),
        (
            "anti_aliased_edges_are_tolerated_and_found_when_strict",
            anti_aliased_edges_are_tolerated_and_found_when_strict,
        ),
        (
            "the_fonts_are_present_and_the_clock_is_fixed",
            the_fonts_are_present_and_the_clock_is_fixed,
        ),
    ];
}

#[cfg(not(feature = "headless"))]
mod shots {
    pub const TESTS: &[(&str, fn())] = &[];
}

fn main() {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    let mut failed = Vec::new();
    let mut ran = 0;
    for (name, test) in shots::TESTS {
        if filter.as_deref().is_some_and(|f| !name.contains(f)) {
            continue;
        }
        ran += 1;
        let ok = std::panic::catch_unwind(test).is_ok();
        println!("test {name} ... {}", if ok { "ok" } else { "FAILED" });
        if !ok {
            failed.push(*name);
        }
    }
    let verdict = if failed.is_empty() { "ok" } else { "FAILED" };
    println!(
        "\ntest result: {verdict}. {} passed; {} failed",
        ran - failed.len(),
        failed.len()
    );
    if !failed.is_empty() {
        std::process::exit(1);
    }
}
