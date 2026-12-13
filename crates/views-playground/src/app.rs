// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    rc::Rc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use ui::{
    AppContext, Context, Entity, FontWeight, IntoElement, ParentElement, Render, SharedString,
    Styled, Subscription, Task, Window,
    component::{
        Disableable, Sizable,
        button::{Button, ButtonVariants},
        h_flex,
        input::{InputEvent, Textarea, TextareaState},
        v_flex,
    },
    div,
};
use views_gpui::ViewPane;
use views_ir::{Limits, Severity};
use views_runtime::{FixtureHost, MemoryStore, Time};

use crate::Replay;

/// Examples offered in the playground, from the corpus.
pub const EXAMPLES: &[(&str, &str)] = &[
    (
        "Seat cost",
        include_str!("../../../corpus/seat-cost-calculator.view"),
    ),
    ("To-do", include_str!("../../../corpus/todo-list.view")),
    (
        "Sales",
        include_str!("../../../corpus/sales-dashboard.view"),
    ),
    ("Quiz", include_str!("../../../corpus/capitals-quiz.view")),
];

/// Characters fed per tick in replay mode, and the tick length.
pub const REPLAY_CHUNK: usize = 6;
pub const REPLAY_TICK: Duration = Duration::from_millis(16);
/// How often the sample host's clock is set from the playground's clock.
pub const CLOCK_TICK: Duration = Duration::from_millis(250);

/// Seconds since 1970 in UTC, by the system's clock.
fn system_seconds() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

/// Where the playground's time comes from: seconds since 1970 in UTC.
#[derive(Clone)]
pub struct Clock {
    now: Rc<dyn Fn() -> f64>,
    timers: bool,
}

impl Clock {
    /// The system's clock. The playground moves on its own: the sample host's clock is set
    /// from it every [`CLOCK_TICK`], and a replay feeds a chunk every [`REPLAY_TICK`].
    pub fn system() -> Self {
        Clock {
            now: Rc::new(system_seconds),
            timers: true,
        }
    }

    /// A clock read from `now`. The playground starts no timers: time passes only when
    /// [`Playground::advance`] is called.
    pub fn manual(now: impl Fn() -> f64 + 'static) -> Self {
        Clock {
            now: Rc::new(now),
            timers: false,
        }
    }

    /// Seconds since 1970 in UTC.
    pub fn now(&self) -> f64 {
        (self.now)()
    }
}

pub struct Playground {
    editor: Entity<TextareaState>,
    pane: Entity<ViewPane>,
    host: Rc<FixtureHost>,
    clock: Clock,
    replay: Option<Replay>,
    replay_task: Option<Task<()>>,
    /// A press to give the window once a replay is in: a point in pixels from its top left.
    press: Option<(f32, f32)>,
    _clock: Option<Task<()>>,
    _subs: Vec<Subscription>,
}

impl Playground {
    /// The playground on the system's clock.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_clock(Clock::system(), window, cx)
    }

    /// The playground on `clock`.
    pub fn with_clock(clock: Clock, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let src = EXAMPLES[0].1;
        let editor = cx.new(|cx| TextareaState::new(window, cx).rows(36).default_value(src));
        // The sample host's clock follows the playground's (in UTC), so timers run here.
        let host = Rc::new(
            views_gpui::fixtures::host()
                .with_time(clock.now(), 0)
                .contained(),
        );
        let view_host = host.clone();
        let pane = cx.new(|_| {
            let mut pane =
                ViewPane::with_host(src, view_host, MemoryStore::handle(), Limits::default());
            pane.set_slot_content(Box::new(views_gpui::fixtures::SampleSlots));
            pane
        });
        let sub = cx.subscribe_in(&editor, window, |this, editor, ev: &InputEvent, _, cx| {
            if let InputEvent::Change = ev {
                // Typing during a replay ends it, and what is in the editor is drawn.
                this.replay = None;
                this.replay_task = None;
                let text = editor.read(cx).value().to_string();
                this.pane.update(cx, |p, cx| {
                    p.set_source(&text, cx);
                });
                cx.notify();
            }
        });
        let ticks = clock.timers.then(|| {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(CLOCK_TICK).await;
                    if this.update(cx, |this, cx| this.sync_clock(cx)).is_err() {
                        break;
                    }
                }
            })
        });
        Playground {
            _clock: ticks,
            editor,
            pane,
            host,
            clock,
            replay: None,
            replay_task: None,
            press: None,
            _subs: vec![sub],
        }
    }

    /// Set the sample host's clock from the playground's, and draw the view again.
    fn sync_clock(&mut self, cx: &mut Context<Self>) {
        let now = self.clock.now();
        self.host
            .advance(now - self.host.time.get().map_or(0.0, |t| t.seconds));
        self.pane.update(cx, |_, cx| cx.notify());
    }

    /// The time the view is given: the playground's clock, in UTC.
    pub fn time(&self) -> Option<Time> {
        self.host.time.get()
    }

    /// Let `dt` pass on a [`Clock::manual`]: the host's clock is set from the clock, and a
    /// replay under way feeds what is due in that time. On [`Clock::system`] the playground's
    /// own timers move time, so this only sets the host's clock and feeds nothing.
    pub fn advance(&mut self, dt: Duration, cx: &mut Context<Self>) {
        self.sync_clock(cx);
        if !self.clock.timers {
            self.feed(dt, cx);
        }
    }

    /// The pane that draws the view.
    pub fn pane(&self) -> &Entity<ViewPane> {
        &self.pane
    }

    /// The text in the editor.
    pub fn editor_text(&self, cx: &ui::App) -> String {
        self.editor.read(cx).value().to_string()
    }

    /// The diagnostics pane's lines, as drawn below the view.
    pub fn diagnostic_lines(&self, cx: &ui::App) -> Vec<String> {
        let pane = self.pane.read(cx);
        crate::diagnostic_lines(pane.source(), &pane.diagnostics())
    }

    /// The pane's diagnostics and the lines made from them, from one read.
    fn diagnostics_and_lines(&self, cx: &ui::App) -> (Vec<views_ir::Diagnostic>, Vec<String>) {
        let pane = self.pane.read(cx);
        let diags = pane.diagnostics();
        let lines = crate::diagnostic_lines(pane.source(), &diags);
        (diags, lines)
    }

    /// Give the editor the keyboard focus, so typed text goes into it.
    pub fn focus_editor(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.editor.update(cx, |e, cx| e.focus(window, cx));
    }

    /// A replay is under way.
    pub fn replaying(&self) -> bool {
        self.replay.is_some()
    }

    /// Open the example at `index` in [`EXAMPLES`], as its button does.
    pub fn open_example(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((_, src)) = EXAMPLES.get(index) {
            self.load(src, window, cx);
        }
    }

    /// Put `src` in the editor and draw it, ending a replay under way.
    pub fn load(&mut self, src: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.replay = None;
        self.replay_task = None;
        self.editor.update(cx, |e, cx| e.set_value(src, window, cx));
        self.pane.update(cx, |p, cx| {
            p.set_source(src, cx);
        });
        cx.notify();
    }

    /// Feed the current source in from empty, [`REPLAY_CHUNK`] characters every
    /// [`REPLAY_TICK`].
    pub fn start_replay(&mut self, cx: &mut Context<Self>) {
        self.start_replay_with(REPLAY_CHUNK, None, cx);
    }

    /// Feed the current source in from empty, `per_tick` characters every [`REPLAY_TICK`],
    /// stopping at byte `stop_at` when given (moved back to the start of a character).
    pub fn start_replay_with(
        &mut self,
        per_tick: usize,
        stop_at: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        let src = self.editor.read(cx).value().to_string();
        self.pane.update(cx, |p, cx| {
            p.set_source("", cx);
        });
        self.replay = Some(Replay::stopping(&src, per_tick, stop_at, REPLAY_TICK));
        self.replay_task = self.clock.timers.then(|| {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(REPLAY_TICK).await;
                    let more = this.update(cx, |this, cx| {
                        this.feed(REPLAY_TICK, cx);
                        this.replay.is_some()
                    });
                    if !matches!(more, Ok(true)) {
                        break;
                    }
                }
            })
        });
        cx.notify();
    }

    /// Press the window at `(x, y)`, in pixels from its top left, once no replay is under way:
    /// on the next frame, or the first frame after the replay is in.
    pub fn press_when_ready(&mut self, x: f32, y: f32, cx: &mut Context<Self>) {
        self.press = Some((x, y));
        cx.notify();
    }

    /// Feed the replay what is due after `dt`; end it once everything is in.
    fn feed(&mut self, dt: Duration, cx: &mut Context<Self>) {
        let Some(replay) = self.replay.as_mut() else {
            return;
        };
        let text = replay.advance(dt);
        if !text.is_empty() {
            self.pane.update(cx, |p, cx| {
                p.append(&text, cx);
            });
        }
        if replay.is_done() {
            self.replay = None;
            self.replay_task = None;
            cx.notify();
        }
    }
}

/// A left press and release at `(x, y)`, given to the window as the platform would.
fn press(window: &mut Window, cx: &mut ui::App, (x, y): (f32, f32)) {
    let position = ui::point(ui::px(x), ui::px(y));
    let events = [
        ui::PlatformInput::MouseMove(ui::MouseMoveEvent {
            position,
            ..Default::default()
        }),
        ui::PlatformInput::MouseDown(ui::MouseDownEvent {
            button: ui::MouseButton::Left,
            position,
            click_count: 1,
            ..Default::default()
        }),
        ui::PlatformInput::MouseUp(ui::MouseUpEvent {
            button: ui::MouseButton::Left,
            position,
            click_count: 1,
            ..Default::default()
        }),
    ];
    for e in events {
        window.dispatch_event(e, cx);
    }
}

impl Render for Playground {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.replay.is_none()
            && let Some(at) = self.press.take()
        {
            window.defer(cx, move |window, cx| press(window, cx, at));
        }
        let theme = views_gpui::style::tokens(cx);
        let (diags, lines) = self.diagnostics_and_lines(cx);
        let replaying = self.replay.is_some();
        let toolbar = h_flex()
            .gap_2()
            .p_2()
            .border_b_1()
            .border_color(theme.border)
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .px_2()
                    .child("Views playground"),
            )
            .children(EXAMPLES.iter().enumerate().map(|(i, (name, src))| {
                Button::new(("example", i))
                    .small()
                    .ghost()
                    .label(*name)
                    .on_click(cx.listener(move |this, _, window, cx| this.load(src, window, cx)))
            }))
            .child(div().flex_1())
            .child(
                Button::new("replay")
                    .small()
                    .primary()
                    .label(if replaying {
                        "Streaming…"
                    } else {
                        "Replay as a stream"
                    })
                    .disabled(replaying)
                    .on_click(cx.listener(|this, _, _, cx| this.start_replay(cx))),
            );
        let diag_list = v_flex()
            .h(ui::px(140.))
            .p_2()
            .gap_1()
            .border_t_1()
            .border_color(theme.border)
            .text_xs()
            .font_family(theme.mono_font_family.clone())
            .children(lines.into_iter().enumerate().map(|(i, line)| {
                // The first line is the count; each other is one diagnostic.
                let color = match i.checked_sub(1).and_then(|k| diags.get(k)) {
                    None => theme.muted_foreground,
                    Some(d) => match d.severity {
                        Severity::Error => theme.danger,
                        Severity::Warning => theme.warning,
                        // Deliberate fallback for a variant a later release may add.
                        _ => theme.muted_foreground,
                    },
                };
                div().text_color(color).child(SharedString::from(line))
            }));
        v_flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(toolbar)
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .child(
                        div()
                            .w(ui::relative(0.42))
                            .h_full()
                            .p_2()
                            .border_r_1()
                            .border_color(theme.border)
                            .font_family(theme.mono_font_family.clone())
                            .text_sm()
                            .child(Textarea::new(&self.editor).h_full()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .overflow_hidden()
                            .child(self.pane.clone()),
                    ),
            )
            .child(diag_list)
    }
}
