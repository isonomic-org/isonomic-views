// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The playground window as a whole: the diagnostics list below the view, the example
//! buttons, "Replay as a stream" and the clock. Time is a test clock moved by hand. The UI
//! platform must be created on the main thread, so this file has its own `main`.

mod runner;

use std::{cell::Cell, rc::Rc, sync::Arc, time::Duration};

use ui::{
    AnyWindowHandle, App, AppContext, Bounds, Context, Entity, HeadlessAppContext, Window,
    WindowBounds, WindowOptions, assets::AllAssets, px, size, test::TestWindowExt,
};
use views_ir::Severity;
use views_playground::{CLOCK_TICK, Clock, EXAMPLES, Playground, REPLAY_CHUNK, REPLAY_TICK};

/// 31 December 2025, 23:59:30 in UTC.
const NEW_YEARS_EVE: f64 = 1_767_225_570.0;

struct Open {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pg: Entity<Playground>,
    /// The test clock: seconds since 1970 in UTC.
    now: Rc<Cell<f64>>,
}

impl Open {
    /// The playground on a test clock at `seconds`, after one frame.
    fn at(seconds: f64) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let now = Rc::new(Cell::new(seconds));
        let read = now.clone();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: Default::default(),
                size: size(px(1280.), px(820.)),
            })),
            focus: false,
            show: false,
            ..Default::default()
        };
        let (h, pg) = cx
            .update(|cx| {
                ui::open_window(options, cx, |window, cx| {
                    cx.new(|cx| {
                        Playground::with_clock(Clock::manual(move || read.get()), window, cx)
                    })
                })
            })
            .expect("window");
        let mut open = Open { cx, h, pg, now };
        open.frame();
        open
    }

    fn frame(&mut self) {
        self.window(|window, cx| window.render_frame(cx));
    }

    fn window(&mut self, f: impl FnOnce(&mut Window, &mut App)) {
        self.cx
            .update_window(self.h, |_, window, cx| f(window, cx))
            .expect("window");
    }

    /// Change the playground, with its window at hand, then draw a frame.
    fn act(&mut self, f: impl FnOnce(&mut Playground, &mut Window, &mut Context<Playground>)) {
        let pg = self.pg.clone();
        self.window(|window, cx| pg.update(cx, |p, cx| f(p, window, cx)));
        self.frame();
    }

    fn read<T>(&mut self, f: impl FnOnce(&Playground, &App) -> T) -> T {
        let pg = self.pg.clone();
        self.cx.update(|cx| f(pg.read(cx), cx))
    }

    /// The source the view is drawn from.
    fn shown_source(&mut self) -> String {
        self.read(|p, cx| p.pane().read(cx).source().to_string())
    }

    /// Let `dt` pass on the test clock, then draw a frame.
    fn pass(&mut self, dt: Duration) {
        self.now.set(self.now.get() + dt.as_secs_f64());
        self.act(|p, _, cx| p.advance(dt, cx));
    }

    /// The text the first `Text` showed in the last frame.
    fn first_text(&mut self) -> String {
        self.read(|p, cx| {
            let pane = p.pane().read(cx);
            pane.find("Text")
                .and_then(|id| pane.shown(id))
                .unwrap_or_default()
                .to_string()
        })
    }
}

/// Given the playground, when a source with an unknown component on line 3 is opened, then
/// the list below the view reads the count and `3:1 unknown-component <Frobnicate> is not in
/// the catalog`; when a clean view is opened instead, the list is only the count.
fn the_list_below_the_view_has_line_column_code_and_message() {
    let src = "<View version=\"0.1\">\n<Text>é😀</Text>\n<Frobnicate />\n</View>";
    let mut o = Open::at(NEW_YEARS_EVE);
    o.act(|p, window, cx| p.load(src, window, cx));
    let lines = o.read(|p, cx| p.diagnostic_lines(cx));
    assert_eq!(lines[0], "1 diagnostics", "{lines:?}");
    assert_eq!(
        lines[1], "3:1 unknown-component <Frobnicate> is not in the catalog",
        "{lines:?}"
    );
    o.act(|p, window, cx| p.load("<View version=\"0.1\"><Text>Hi</Text></View>", window, cx));
    let lines = o.read(|p, cx| p.diagnostic_lines(cx));
    assert_eq!(lines, ["0 diagnostics"]);
}

/// Given the playground, when each example's button is pressed, then the editor and the view
/// hold that example's corpus source and the list below shows no error.
fn each_example_button_opens_its_view() {
    let mut o = Open::at(NEW_YEARS_EVE);
    assert_eq!(
        o.shown_source(),
        EXAMPLES[0].1,
        "the first example is open at start"
    );
    for i in (1..EXAMPLES.len()).chain([0]) {
        let (name, src) = EXAMPLES[i];
        o.window(|window, cx| window.click(("example", i), cx));
        o.frame();
        assert_eq!(o.read(|p, cx| p.editor_text(cx)), src, "{name}: editor");
        assert_eq!(o.shown_source(), src, "{name}: view");
        let errors: Vec<String> = o.read(|p, cx| {
            p.pane()
                .read(cx)
                .diagnostics()
                .into_iter()
                .filter(|d| d.severity == Severity::Error)
                .map(|d| d.code)
                .collect()
        });
        assert!(errors.is_empty(), "{name}: {errors:?}");
    }
}

/// Given an example open, when "Replay as a stream" is pressed, then the view starts empty
/// and gains six characters for every 16 ms that pass, never more and never sooner, until
/// the whole source is in and the replay ends.
fn the_replay_feeds_six_characters_every_16_ms() {
    assert_eq!((REPLAY_CHUNK, REPLAY_TICK), (6, Duration::from_millis(16)));
    let src = "<View version=\"0.1\">\n  <Text>é😀 streamed</Text>\n</View>";
    let chars: Vec<char> = src.chars().collect();
    let upto = |n: usize| -> String { chars[..n.min(chars.len())].iter().collect() };
    let mut o = Open::at(NEW_YEARS_EVE);
    o.act(|p, window, cx| p.load(src, window, cx));
    o.window(|window, cx| window.click("replay", cx));
    o.frame();
    assert!(o.read(|p, _| p.replaying()));
    assert_eq!(o.shown_source(), "");
    o.pass(Duration::from_millis(15));
    assert_eq!(o.shown_source(), "", "nothing before the first tick");
    o.pass(Duration::from_millis(1));
    assert_eq!(o.shown_source(), upto(6));
    o.pass(Duration::from_millis(16));
    assert_eq!(o.shown_source(), upto(12));
    o.pass(Duration::from_millis(40));
    assert_eq!(
        o.shown_source(),
        upto(24),
        "two whole ticks; 8 ms carry over"
    );
    o.pass(Duration::from_millis(8));
    assert_eq!(o.shown_source(), upto(30));
    let mut ticks = 0;
    while o.read(|p, _| p.replaying()) {
        o.pass(REPLAY_TICK);
        ticks += 1;
        assert!(ticks < 100, "the replay does not end");
    }
    assert!(30 + ticks * 6 >= chars.len(), "{ticks} ticks");
    assert!(30 + ticks * 6 < chars.len() + 6, "{ticks} ticks");
    assert_eq!(o.shown_source(), src);
    assert_eq!(o.read(|p, cx| p.editor_text(cx)), src);
    o.pass(Duration::from_millis(160));
    assert_eq!(o.shown_source(), src, "nothing is fed once it ends");
}

/// Given the playground on a clock 30 seconds before the new year in UTC, then the view is
/// given that time with no offset, and `today()` and `formatTime(now())` show it; when a
/// minute passes and the clock tick runs, the view shows the new year.
fn the_clock_is_set_from_the_clock_in_utc() {
    let mut o = Open::at(NEW_YEARS_EVE);
    let t = o.read(|p, _| p.time()).expect("a time");
    assert_eq!((t.seconds, t.offset_minutes), (NEW_YEARS_EVE, 0));
    let src = "<View version=\"0.1\"><Text>{formatDate(today())} {formatTime(now())}</Text></View>";
    o.act(|p, window, cx| p.load(src, window, cx));
    assert_eq!(o.first_text(), "Dec 31, 2025 23:59");
    o.pass(Duration::from_secs(60));
    let t = o.read(|p, _| p.time()).expect("a time");
    assert_eq!((t.seconds, t.offset_minutes), (NEW_YEARS_EVE + 60.0, 0));
    assert_eq!(o.first_text(), "Jan 1, 2026 00:00");
    o.now.set(o.now.get() + 3600.0);
    o.act(|p, _, cx| p.advance(CLOCK_TICK, cx));
    assert_eq!(
        o.first_text(),
        "Jan 1, 2026 01:00",
        "set from the clock, not by the step"
    );
}

/// Given a view in the editor, when a replay starts at three characters a tick and stops at
/// byte 10, then each tick feeds three characters and the stream ends at the tenth byte.
fn a_replay_runs_at_a_speed_and_stops_at_a_byte() {
    let src = "<View version=\"0.1\"><Text>x</Text></View>";
    let mut o = Open::at(NEW_YEARS_EVE);
    o.act(|p, window, cx| p.load(src, window, cx));
    o.act(|p, _, cx| p.start_replay_with(3, Some(10), cx));
    o.pass(REPLAY_TICK);
    assert_eq!(o.shown_source(), &src[..3]);
    for _ in 0..10 {
        o.pass(REPLAY_TICK);
    }
    assert!(!o.read(|p, _| p.replaying()));
    assert_eq!(o.shown_source(), &src[..10]);
}

/// Given a press asked for during a replay, when frames pass while it runs, then nothing is
/// pressed; when the replay is in, the window is pressed there: here the button of the second
/// example, which then shows.
fn a_press_waits_for_the_stream_and_reaches_the_window() {
    let mut o = Open::at(NEW_YEARS_EVE);
    let mut at = None;
    o.window(|window, _| at = Some(window.find(("example", 1usize)).bounds().center()));
    let at = at
        .map(|p| (f32::from(p.x), f32::from(p.y)))
        .unwrap_or_default();
    o.act(|p, _, cx| p.start_replay_with(1_000_000, None, cx));
    o.act(|p, _, cx| p.press_when_ready(at.0, at.1, cx));
    o.frame();
    o.frame();
    assert!(o.read(|p, _| p.replaying()), "the press waits");
    assert_eq!(o.shown_source(), "");
    o.pass(REPLAY_TICK);
    o.frame();
    assert!(!o.read(|p, _| p.replaying()));
    assert_eq!(
        o.shown_source(),
        EXAMPLES[1].1,
        "the press opened the second example"
    );
}

/// Given a replay under way, when the reader types in the editor, then the replay ends and the
/// view is drawn from what the editor holds, typing included.
fn typing_during_a_replay_ends_it_and_counts() {
    let src = "<View version=\"0.1\"><Text>abc</Text></View>";
    let mut o = Open::at(NEW_YEARS_EVE);
    o.act(|p, window, cx| p.load(src, window, cx));
    o.act(|p, _, cx| p.start_replay(cx));
    o.pass(REPLAY_TICK);
    assert!(o.read(|p, _| p.replaying()));
    o.act(|p, window, cx| p.focus_editor(window, cx));
    o.window(|window, cx| window.input("Z", cx));
    o.frame();
    assert!(!o.read(|p, _| p.replaying()));
    let typed = o.read(|p, cx| p.editor_text(cx));
    assert!(
        typed.contains('Z') && typed.len() == src.len() + 1,
        "{typed}"
    );
    assert_eq!(o.shown_source(), typed);
    o.pass(REPLAY_TICK * 4);
    assert_eq!(o.shown_source(), typed, "nothing more is fed");
}

/// Given the playground open in light, when the appearance turns dark and back, then the next
/// frame draws in it and the view keeps its source, state and diagnostics.
fn a_theme_switch_while_open_is_followed() {
    let mut o = Open::at(NEW_YEARS_EVE);
    let before = (o.shown_source(), o.read(|p, cx| p.diagnostic_lines(cx)));
    let text = o.first_text();
    let mut backgrounds = vec![];
    for look in [views_gpui::Appearance::Dark, views_gpui::Appearance::Light] {
        o.cx.update(|cx| views_gpui::set_appearance(look, cx));
        o.frame();
        assert_eq!(o.cx.update(|cx| views_gpui::appearance(cx)), look);
        backgrounds.push(o.cx.update(|cx| views_gpui::style::tokens(cx).background));
        let mut replay = None;
        o.window(|window, _| replay = window.try_find("replay").map(|s| s.visible()));
        assert_eq!(replay, Some(true), "the playground is drawn in {look:?}");
        assert_eq!(o.first_text(), text, "the view is drawn in {look:?}");
        assert_eq!(
            (o.shown_source(), o.read(|p, cx| p.diagnostic_lines(cx))),
            before
        );
    }
    assert_ne!(backgrounds[0], backgrounds[1]);
}

/// Given a source at the size limit, and one a byte over it, when each is opened, then the
/// view draws, and the one over the limit says `limit-source` and draws what came before.
fn a_source_at_the_size_limit_draws() {
    let limit = views_ir::Limits::default().max_source;
    let head = "<View version=\"0.1\"><Text>";
    let tail = "</Text></View>";
    let at = format!(
        "{head}{}{tail}",
        "a".repeat(limit - head.len() - tail.len())
    );
    assert_eq!(at.len(), limit);
    let mut o = Open::at(NEW_YEARS_EVE);
    o.act(|p, window, cx| p.load(&at, window, cx));
    assert_eq!(o.read(|p, cx| p.editor_text(cx)).len(), limit);
    assert!(
        !o.read(|p, cx| p.diagnostic_lines(cx))
            .iter()
            .any(|l| l.contains("limit-source"))
    );
    let over = format!(
        "{head}{}{tail}",
        "a".repeat(limit + 1 - head.len() - tail.len())
    );
    o.act(|p, window, cx| p.load(&over, window, cx));
    let lines = o.read(|p, cx| p.diagnostic_lines(cx));
    assert!(
        lines.iter().any(|l| l.contains("limit-source")),
        "{lines:?}"
    );
    assert!(o.first_text().starts_with("aaa"));
}

fn main() {
    runner::run(
        "app",
        &[
            (
                "a_replay_runs_at_a_speed_and_stops_at_a_byte",
                a_replay_runs_at_a_speed_and_stops_at_a_byte,
            ),
            (
                "a_press_waits_for_the_stream_and_reaches_the_window",
                a_press_waits_for_the_stream_and_reaches_the_window,
            ),
            (
                "typing_during_a_replay_ends_it_and_counts",
                typing_during_a_replay_ends_it_and_counts,
            ),
            (
                "a_theme_switch_while_open_is_followed",
                a_theme_switch_while_open_is_followed,
            ),
            (
                "a_source_at_the_size_limit_draws",
                a_source_at_the_size_limit_draws,
            ),
            (
                "the_list_below_the_view_has_line_column_code_and_message",
                the_list_below_the_view_has_line_column_code_and_message,
            ),
            (
                "each_example_button_opens_its_view",
                each_example_button_opens_its_view,
            ),
            (
                "the_replay_feeds_six_characters_every_16_ms",
                the_replay_feeds_six_characters_every_16_ms,
            ),
            (
                "the_clock_is_set_from_the_clock_in_utc",
                the_clock_is_set_from_the_clock_in_utc,
            ),
        ],
    );
}
