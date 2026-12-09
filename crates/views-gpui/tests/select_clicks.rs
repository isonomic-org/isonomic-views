// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Selecting text by clicks: a double click selects a word, a triple click the block, and a
//! shift-click extends the selection, from a single click or by words from a double click.
//! The window's text selection does all three for the text a view draws. Also the
//! `truncate` class, which keeps text to one line cut with an ellipsis.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

mod runner;

use std::sync::Arc;

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, Modifiers, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Point, WindowBounds,
    WindowOptions, assets::AllAssets, base::TextSelection, point, px, size, test::TestWindowExt,
};
use views_gpui::ViewPane;

const WIDTH: f32 = 720.;
const HEIGHT: f32 = 900.;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    _pane: Entity<ViewPane>,
}

impl Shown {
    fn with(src: &str) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let src = src.to_string();
        let (h, pane) = cx
            .update(|cx| {
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(WIDTH), px(HEIGHT)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| ViewPane::new(&src)),
                )
            })
            .expect("window");
        let mut s = Self { cx, h, _pane: pane };
        s.settle();
        s
    }

    fn settle(&mut self) {
        for _ in 0..2 {
            self.cx.run_until_parked();
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
        }
    }

    fn selected(&mut self) -> String {
        self.cx
            .update_window(self.h, |_, window, cx| {
                TextSelection::selected_text(window, cx)
            })
            .expect("selection")
    }

    fn send(&mut self, input: PlatformInput) {
        self.cx
            .update_window(self.h, |_, window, cx| {
                window.dispatch_event(input, cx);
            })
            .expect("event");
        self.settle();
    }

    /// One press and release of `clicks` clicks at `at`, sent as the platform sends them;
    /// then the selected text.
    fn click(&mut self, at: Point<Pixels>, clicks: usize, modifiers: Modifiers) -> String {
        self.send(PlatformInput::MouseMove(MouseMoveEvent {
            position: at,
            pressed_button: None,
            modifiers,
        }));
        self.send(PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position: at,
            modifiers,
            click_count: clicks,
            first_mouse: false,
        }));
        self.send(PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position: at,
            modifiers,
            click_count: clicks,
        }));
        self.selected()
    }

    /// A double click: a first click, then a second with a count of two.
    fn double_click(&mut self, at: Point<Pixels>) -> String {
        self.click(at, 1, Modifiers::default());
        self.click(at, 2, Modifiers::default())
    }

    fn triple_click(&mut self, at: Point<Pixels>) -> String {
        self.double_click(at);
        self.click(at, 3, Modifiers::default())
    }

    fn shift_click(&mut self, at: Point<Pixels>) -> String {
        self.click(at, 1, Modifiers::shift())
    }

    fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>) -> String {
        self.cx
            .update_window(self.h, |_, window, cx| window.drag(from, to, cx))
            .expect("drag");
        self.settle();
        self.selected()
    }

    /// The middle of the `nth` line of selectable text, counted from the top along `x`.
    fn on_line(&mut self, nth: usize, x: f32) -> Point<Pixels> {
        let mut rows: Vec<(f32, f32)> = Vec::new();
        let mut y = 0.;
        while y < 300. {
            let p = point(px(x), px(y));
            // The window answers for the point the pointer is over in the last frame.
            let on = self
                .cx
                .update_window(self.h, |_, window, cx| {
                    let pointer = PlatformInput::MouseMove(MouseMoveEvent {
                        position: p,
                        pressed_button: None,
                        modifiers: Modifiers::default(),
                    });
                    window.dispatch_event(pointer, cx);
                    window.render_frame(cx);
                    TextSelection::is_selectable_at(p, window, cx)
                })
                .expect("window");
            if on {
                match rows.last_mut() {
                    Some(last) if last.1 + 2. >= y => last.1 = y,
                    _ => rows.push((y, y)),
                }
            }
            y += 2.;
        }
        let (top, bottom) = rows[nth];
        point(px(x), px((top + bottom) / 2.))
    }

    /// What each drawn line shows, read by a drag across the window every 5 pixels down,
    /// grouped by the `END` texts that follow them; the scan stops after `blocks` of them.
    fn blocks(&mut self, blocks: usize) -> Vec<Vec<String>> {
        let mut out = vec![Vec::new()];
        let mut last = String::new();
        let mut y = 2.;
        while y < HEIGHT && out.len() <= blocks {
            let line = self.drag(point(px(2.), px(y)), point(px(WIDTH - 2.), px(y)));
            if !line.is_empty() && line != last {
                if line == "END" {
                    out.push(Vec::new());
                } else {
                    out.last_mut().expect("a block").push(line.clone());
                }
                last = line;
            }
            y += 5.;
        }
        out.truncate(blocks);
        assert_eq!(out.len(), blocks, "found {out:?}");
        out
    }
}

const TWO: &str = r#"<View version="0.1">
  <Text>Seats cost forty nine dollars.</Text>
  <Text>Delta epsilon zeta</Text>
</View>"#;

const FIRST: &str = "Seats cost forty nine dollars.";
const SECOND: &str = "Delta epsilon zeta";
const WORDS: [&str; 5] = ["Seats", "cost", "forty", "nine", "dollars"];

/// Whether `part` of `whole`, from its start, ends where a word ends.
fn ends_a_word(whole: &str, part: &str) -> bool {
    whole[part.len()..]
        .chars()
        .next()
        .is_none_or(|c| !c.is_alphanumeric())
}

/// Whether `part` of `whole`, at its end, starts where a word starts.
fn starts_a_word(whole: &str, part: &str) -> bool {
    whole[..whole.len() - part.len()]
        .chars()
        .last()
        .is_none_or(|c| !c.is_alphanumeric())
}

fn a_double_click_selects_one_word() {
    let mut s = Shown::with(TWO);
    let p = s.on_line(0, 60.);
    let word = s.double_click(p);
    assert!(WORDS.contains(&word.as_str()), "selected {word:?}");
}

/// Wherever a double click lands on the line, it selects one whole word or nothing, never
/// white space.
fn double_clicks_along_a_line_select_whole_words() {
    let mut s = Shown::with(TWO);
    let y = s.on_line(0, 30.).y;
    for i in 0..20 {
        let word = s.double_click(point(px(4. + i as f32 * 14.), y));
        assert!(
            word.is_empty() || WORDS.contains(&word.as_str()) || word == ".",
            "selected {word:?}"
        );
    }
}

fn a_triple_click_selects_the_block() {
    let mut s = Shown::with(TWO);
    let p = s.on_line(0, 60.);
    assert_eq!(s.triple_click(p), FIRST);
    let p = s.on_line(1, 60.);
    assert_eq!(s.triple_click(p), SECOND);
}

/// A click and a shift-click: the selection, across two paragraphs, from the click.
fn click_then_shift_click(x: f32) -> (String, String) {
    let mut s = Shown::with(TWO);
    let start = s.on_line(0, 20.);
    assert_eq!(s.click(start, 1, Modifiers::default()), "");
    let end = s.on_line(1, x);
    let both = s.shift_click(end);
    let (head, tail) = both.split_once('\n').expect("two lines");
    (head.to_string(), tail.to_string())
}

/// The first point along the second paragraph where a plain shift-click ends inside a word.
fn inside_a_word() -> (f32, String, String) {
    (30..160)
        .step_by(6)
        .map(|x| x as f32)
        .find_map(|x| {
            let (head, tail) = click_then_shift_click(x);
            (!tail.is_empty() && !ends_a_word(SECOND, &tail)).then_some((x, head, tail))
        })
        .expect("a point inside a word")
}

/// A click in the first paragraph and a shift-click inside a word of the second select from
/// the one point to the other, across both: from inside the first word, to inside the last.
fn a_shift_click_extends_the_selection() {
    let (_, head, tail) = inside_a_word();
    assert!(FIRST.ends_with(&head) && head.len() > 20, "{head:?}");
    assert!(
        !starts_a_word(FIRST, &head),
        "from the click, inside a word: {head:?}"
    );
    assert!(SECOND.starts_with(&tail), "{tail:?}");
}

/// After a double click, a shift-click at the same point inside a word extends to the end of
/// that word, and the selection starts at the start of the double-clicked word.
fn a_shift_click_after_a_double_click_extends_by_words() {
    let (x, _, plain) = inside_a_word();
    let mut s = Shown::with(TWO);
    let p = s.on_line(0, 20.);
    let word = s.double_click(p);
    assert!(WORDS.contains(&word.as_str()), "selected {word:?}");
    let end = s.on_line(1, x);
    let both = s.shift_click(end);
    let (head, tail) = both.split_once('\n').expect("two lines");
    assert!(
        head.starts_with(&word) && FIRST.ends_with(head),
        "selected {both:?}"
    );
    assert!(starts_a_word(FIRST, head), "selected {both:?}");
    assert!(
        ["Delta", "Delta epsilon", "Delta epsilon zeta"].contains(&tail),
        "selected {both:?}"
    );
    assert!(tail.len() > plain.len(), "{tail:?} against {plain:?}");
}

const LONG: &str = "The quick brown fox jumps over the lazy dog, and then it does it again, and \
                    again, because a clamp needs more text than two lines can hold, so this \
                    sentence keeps going well past the edge of the window and round onto a \
                    third and a fourth line, and then a fifth for good measure.";

fn one_cut_line(block: &[String]) -> bool {
    block.len() == 1 && block[0].ends_with('…') && LONG.starts_with(block[0].trim_end_matches('…'))
}

/// `truncate` on a long text, or on a column around it, draws it on one line cut with an
/// ellipsis, the same line as `lines={1}`.
fn truncate_draws_one_line_with_an_ellipsis() {
    let mut s = Shown::with(&format!(
        r#"<View version="0.1">
  <Text class="truncate">{LONG}</Text>
  <Text>END</Text>
  <Col class="truncate">
    <Text>{LONG}</Text>
    <Text>END</Text>
  </Col>
  <Text lines={{1}}>{LONG}</Text>
  <Text>END</Text>
  <Text>{LONG}</Text>
  <Text>END</Text>
</View>"#
    ));
    let b = s.blocks(4);
    assert!(b[..3].iter().all(|b| one_cut_line(b)), "{b:?}");
    assert_eq!(b[0], b[2], "truncate and one line cut alike");
    assert!(b[3].len() > 2, "without either the text wraps: {b:?}");
}

/// With `lines` as well, `truncate` on the text or on a container around it still draws one
/// line: the text is cut where that line ends, so the ellipsis is in view and the selection holds only what is drawn.
fn truncate_with_lines_cuts_at_the_one_line() {
    let mut s = Shown::with(&format!(
        r#"<View version="0.1">
  <Text class="truncate" lines={{3}}>{LONG}</Text>
  <Text>END</Text>
  <Col class="truncate"><Text lines={{3}}>{LONG}</Text></Col>
  <Text>END</Text>
</View>"#
    ));
    let drawn = s.blocks(2);
    assert!(drawn.iter().all(|b| one_cut_line(b)), "{drawn:?}");
    let all = s.drag(
        point(px(2.), px(2.)),
        point(px(WIDTH - 4.), px(HEIGHT - 4.)),
    );
    assert_eq!(all, format!("{}\nEND\n{}\nEND", drawn[0][0], drawn[1][0]));
}

const TESTS: &[(&str, fn())] = &[
    (
        "a_double_click_selects_one_word",
        a_double_click_selects_one_word,
    ),
    (
        "double_clicks_along_a_line_select_whole_words",
        double_clicks_along_a_line_select_whole_words,
    ),
    (
        "a_triple_click_selects_the_block",
        a_triple_click_selects_the_block,
    ),
    (
        "a_shift_click_extends_the_selection",
        a_shift_click_extends_the_selection,
    ),
    (
        "a_shift_click_after_a_double_click_extends_by_words",
        a_shift_click_after_a_double_click_extends_by_words,
    ),
    (
        "truncate_draws_one_line_with_an_ellipsis",
        truncate_draws_one_line_with_an_ellipsis,
    ),
    (
        "truncate_with_lines_cuts_at_the_one_line",
        truncate_with_lines_cuts_at_the_one_line,
    ),
];

fn main() {
    runner::run("select_clicks", TESTS);
}
