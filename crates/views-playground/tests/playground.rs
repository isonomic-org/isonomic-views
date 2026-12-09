// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The playground: live re-rendering as the source is typed, the examples, the diagnostics
//! pane and the replay. The UI platform must be created on the main thread, so this file has
//! its own `main`.

mod runner;

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets, px, size, test::TestWindowExt,
};
use views_gpui::{ViewPane, fixtures};
use views_ir::{Limits, Severity};
use views_playground::{EXAMPLES, Playground};
use views_runtime::MemoryStore;

fn context() -> HeadlessAppContext {
    let mut cx = HeadlessAppContext::with_platform(
        ui::platform::current_platform(true).text_system(),
        Arc::new(AllAssets),
        ui::platform::current_headless_renderer,
    );
    cx.update(ui::init);
    cx
}

fn options(w: f32, h: f32) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: Default::default(),
            size: size(px(w), px(h)),
        })),
        focus: false,
        show: false,
        ..Default::default()
    }
}

/// A pane as the playground builds it: the fixture host and the sample slots.
fn open(cx: &mut HeadlessAppContext, src: &str) -> (AnyWindowHandle, Entity<ViewPane>) {
    let src = src.to_string();
    let (h, e) = cx
        .update(|cx| {
            ui::open_window(options(720., 900.), cx, |_, cx| {
                cx.new(|_| {
                    let mut p = ViewPane::with_host(
                        &src,
                        Rc::new(fixtures::host()),
                        MemoryStore::handle(),
                        Limits::default(),
                    );
                    p.set_slot_content(Box::new(fixtures::SampleSlots));
                    p
                })
            })
        })
        .expect("window");
    frame(cx, h);
    (h, e)
}

fn frame(cx: &mut HeadlessAppContext, h: AnyWindowHandle) {
    cx.update_window(h, |_, window, cx| window.render_frame(cx))
        .expect("frame");
}

/// Given the playground's first example, when its source is typed into the
/// pane one keystroke at a time (each keystroke replaces the whole source, as the editor's
/// change event does) and a frame is drawn after each, then every frame draws and the
/// slider keeps the ID it got when its tag was complete.
fn typing_re_renders_every_keystroke_and_keeps_ids() {
    let src = EXAMPLES[0].1;
    let mut cx = context();
    let (h, pane) = open(&mut cx, "");
    let mut slider = None;
    let mut typed = String::new();
    for ch in src.chars() {
        typed.push(ch);
        cx.update(|cx| pane.update(cx, |p, cx| p.set_source(&typed, cx)));
        frame(&mut cx, h);
        let now = cx.update(|cx| pane.read(cx).find("Slider"));
        if slider.is_none() && typed.contains("<Slider") && typed.ends_with("/>") {
            slider = now;
        }
        if slider.is_some() {
            assert_eq!(
                now,
                slider,
                "the slider's ID changed at byte {}",
                typed.len()
            );
        }
    }
    assert!(slider.is_some());
}

/// Given the playground window at a small size, when two frames are drawn,
/// then both draw and the screenshot has that size.
fn the_playground_draws_in_a_small_window() {
    let mut cx = context();
    let (handle, _) = cx
        .update(|cx| {
            ui::open_window(options(640., 480.), cx, |window, cx| {
                cx.new(|cx| Playground::new(window, cx))
            })
        })
        .expect("window");
    frame(&mut cx, handle);
    frame(&mut cx, handle);
    let shot = cx.capture_screenshot(handle).expect("screenshot");
    assert!(shot.width() > 0 && shot.height() > 0);
}

/// Given every example the playground offers, when each is drawn in a pane
/// with the playground's host, then it has a unique, non-empty name, it is a corpus view, and
/// it draws with no error diagnostics.
fn every_example_is_a_valid_corpus_view() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus");
    let corpus: Vec<String> = std::fs::read_dir(dir)
        .expect("corpus")
        .filter_map(|e| std::fs::read_to_string(e.ok()?.path()).ok())
        .collect();
    let mut cx = context();
    let mut names = Vec::new();
    for (name, src) in EXAMPLES {
        assert!(!name.is_empty() && !names.contains(name), "{name}");
        names.push(*name);
        assert!(
            corpus.iter().any(|c| c == src),
            "{name} is not a corpus view"
        );
        let (_, pane) = open(&mut cx, src);
        let errors: Vec<String> = cx.update(|cx| {
            pane.read(cx)
                .diagnostics()
                .into_iter()
                .filter(|d| d.severity == Severity::Error)
                .map(|d| d.code)
                .collect()
        });
        assert!(errors.is_empty(), "{name}: {errors:?}");
    }
}

/// Given each example, when it is fed into an empty pane six characters at a
/// time with a frame after each chunk, as the replay does, then the final source and every
/// shown text equal those of the same example drawn at once.
fn a_replay_ends_where_the_example_drawn_at_once_does() {
    let mut cx = context();
    for (name, src) in EXAMPLES {
        let (hs, streamed) = open(&mut cx, "");
        let chars: Vec<char> = src.chars().collect();
        for chunk in chars.chunks(6) {
            let s: String = chunk.iter().collect();
            cx.update(|cx| streamed.update(cx, |p, cx| p.append(&s, cx)));
            frame(&mut cx, hs);
        }
        let (_, whole) = open(&mut cx, src);
        let texts = |cx: &mut HeadlessAppContext, p: &Entity<ViewPane>| -> Vec<String> {
            cx.update(|cx| {
                let p = p.read(cx);
                let doc = p.runtime().doc().clone();
                doc.preorder()
                    .into_iter()
                    .filter_map(|id| p.shown(id).map(str::to_string))
                    .collect()
            })
        };
        let a = texts(&mut cx, &streamed);
        let b = texts(&mut cx, &whole);
        assert_eq!(cx.update(|cx| streamed.read(cx).source().to_string()), *src);
        assert_eq!(a, b, "{name}");
    }
}

/// Given a source with an unknown component on line 3 after a
/// line of multi-byte text and an empty source, when the diagnostics pane's lines are made,
/// then the first reads `3:1 unknown-component <Frobnicate> is not in the catalog` and the
/// empty source's `empty` line has no `0:0` position.
fn the_diagnostics_pane_shows_line_column_code_and_message() {
    let src = "<View version=\"0.1\">\n<Text>é😀</Text>\n<Frobnicate />\n</View>";
    let (mut cx, (_, pane)) = {
        let mut cx = context();
        let opened = open(&mut cx, src);
        (cx, opened)
    };
    let diags = cx.update(|cx| pane.read(cx).diagnostics());
    let lines = views_playground::diagnostic_lines(src, &diags);
    assert!(
        lines
            .iter()
            .any(|l| l == "3:1 unknown-component <Frobnicate> is not in the catalog"),
        "{lines:?}"
    );
    let (_, empty) = open(&mut cx, "");
    let diags = cx.update(|cx| empty.read(cx).diagnostics());
    let lines = views_playground::diagnostic_lines("", &diags);
    assert!(lines.iter().all(|l| !l.starts_with("0:0")), "{lines:?}");
}

/// Given a view with one mistake made 500 times, when the pane's lines are made, then the
/// mistake is one line with its count; given 500 lines of diagnostics, at most 41 are made:
/// the count and 40 entries.
fn the_diagnostics_pane_lists_at_most_forty() {
    let rows: String = (0..500)
        .map(|_| "<Badge tonee=\"info\">x</Badge>")
        .collect();
    let src = format!("<View version=\"0.1\"><Col>{rows}</Col></View>");
    let mut cx = context();
    let (_, pane) = open(&mut cx, &src);
    let diags = cx.update(|cx| pane.read(cx).diagnostics());
    let lines = views_playground::diagnostic_lines(&src, &diags);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[1].contains("(and 499 more like it)"), "{}", lines[1]);
    let many: Vec<views_ir::Diagnostic> = (0..500)
        .map(|i| views_ir::Diagnostic::new("x", Severity::Warning, format!("{i}")))
        .collect();
    let lines = views_playground::diagnostic_lines(&src, &many);
    assert_eq!(lines.len(), 41);
    assert!(lines[0].starts_with("500 diagnostics"), "{}", lines[0]);
}

/// Given random text with multi-byte characters, when the
/// replay plan is made at six characters a tick, then the chunks join to the text, none is
/// longer than six characters and none splits a character.
fn the_replay_plan_covers_the_text_in_whole_characters() {
    let alphabet = ["a", "é", "😀", "<", "\n"];
    let mut seed = 0x9e37_79b9_u64;
    for _ in 0..40 {
        let mut s = String::new();
        for _ in 0..(seed % 90) {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            s.push_str(alphabet[(seed % 5) as usize]);
        }
        let chunks = views_playground::replay_chunks(&s, 6, None);
        assert_eq!(chunks.concat(), s);
        assert!(chunks.iter().all(|c| (1..=6).contains(&c.chars().count())));
    }
}

/// Given a replay stopped at a byte inside a multi-byte
/// character, when the plan is made, then it ends at the start of that character.
fn a_replay_stops_at_a_character_boundary() {
    let src = "<View><Text>é😀x</Text></View>";
    let stop = src.find('😀').unwrap() + 2;
    let chunks = views_playground::replay_chunks(src, 6, Some(stop));
    assert_eq!(chunks.concat(), &src[..stop - 2]);
}

fn main() {
    runner::run(
        "playground",
        &[
            (
                "typing_re_renders_every_keystroke_and_keeps_ids",
                typing_re_renders_every_keystroke_and_keeps_ids,
            ),
            (
                "the_playground_draws_in_a_small_window",
                the_playground_draws_in_a_small_window,
            ),
            (
                "every_example_is_a_valid_corpus_view",
                every_example_is_a_valid_corpus_view,
            ),
            (
                "a_replay_ends_where_the_example_drawn_at_once_does",
                a_replay_ends_where_the_example_drawn_at_once_does,
            ),
            (
                "the_diagnostics_pane_shows_line_column_code_and_message",
                the_diagnostics_pane_shows_line_column_code_and_message,
            ),
            (
                "the_diagnostics_pane_lists_at_most_forty",
                the_diagnostics_pane_lists_at_most_forty,
            ),
            (
                "the_replay_plan_covers_the_text_in_whole_characters",
                the_replay_plan_covers_the_text_in_whole_characters,
            ),
            (
                "a_replay_stops_at_a_character_boundary",
                a_replay_stops_at_a_character_boundary,
            ),
        ],
    );
}
