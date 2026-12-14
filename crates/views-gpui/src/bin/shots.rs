// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Render views offscreen to PNG files: `views-shots <out-dir> <file.view>...`.
//! Writes `<name>-light.png` and `<name>-dark.png` and prints one line per file. A file
//! `<name>.drag` beside a view holds four numbers, `x0 y0 x1 y1`: the shot is taken after
//! the pointer drags from the first point to the second, which is how it shows a selection.
//! A view in a folder named `conversation` is drawn in the conversation tier.

use std::rc::Rc;

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "target/screenshots".into());
    let _ = std::fs::create_dir_all(&out);
    let mut cx = views_gpui::headless::context();
    // Shots made with a fallback font differ in every glyph: stop and say which is missing.
    let missing = views_gpui::headless::missing_fonts(&mut cx);
    if !missing.is_empty() {
        eprintln!("fonts not found: {}", missing.join(", "));
        std::process::exit(1);
    }
    let mut failed = 0;
    for path in args {
        let src = std::fs::read_to_string(&path).unwrap_or_default();
        let name = std::path::Path::new(&path)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        // `<name>.drag` holds a pointer drag to make before the shot (`x0 y0 x1 y1`), and
        // optionally the height of the window, for a shot that is not cropped.
        let nums: Vec<f32> =
            std::fs::read_to_string(std::path::Path::new(&path).with_extension("drag"))
                .map(|s| {
                    s.split_whitespace()
                        .filter_map(|w| w.parse().ok())
                        .collect()
                })
                .unwrap_or_default();
        let in_talk = std::path::Path::new(&path)
            .parent()
            .is_some_and(|d| d.ends_with("conversation"));
        let tier = match in_talk {
            true => views_runtime::Tier::Conversation,
            false => views_runtime::Tier::Base,
        };
        let drag = nums.get(..4).and_then(|n| <[f32; 4]>::try_from(n).ok());
        let height = nums.get(4).copied();
        for dark in [false, true] {
            let mode = if dark { "dark" } else { "light" };
            match views_gpui::headless::render_after(
                &mut cx,
                &src,
                dark,
                720.0,
                // One request is never answered, so a view can be shot while it waits. A view
                // in a `conversation` folder is drawn in the conversation tier.
                Rc::new(
                    views_gpui::fixtures::host()
                        .with_later("build_report")
                        .in_tier(tier),
                ),
                drag,
                height,
            ) {
                Ok(s) => {
                    let file = format!("{out}/{name}-{mode}.png");
                    match s.image.save(&file) {
                        Ok(()) => println!(
                            "{file} {}x{} first={}us warm={}us{}",
                            s.image.width(),
                            s.image.height(),
                            s.first_frame_us,
                            s.warm_frame_us,
                            if s.truncated { " TRUNCATED" } else { "" }
                        ),
                        Err(e) => {
                            failed += 1;
                            eprintln!("{file}: {e}");
                        }
                    }
                }
                Err(e) => {
                    failed += 1;
                    eprintln!("{path} ({mode}): {e}");
                }
            }
        }
    }
    std::process::exit(if failed > 0 { 1 } else { 0 });
}
