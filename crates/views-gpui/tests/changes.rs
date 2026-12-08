// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for `onChange` on `TextField`, `TextArea` and `Slider`, which runs after
//! the bound value changes with the new value as `event`, and for the props of the controls,
//! containers and overlays that no corpus view uses: each draws with no diagnostic.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

#[allow(dead_code)]
mod runner;
#[allow(dead_code)]
mod theme_support;

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets,
    component::{
        input::InputEvent,
        slider::{SliderEvent, SliderValue},
    },
    px, size,
    test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::Limits;
use views_runtime::{DenyAll, MemoryStore};

const FIELDS: &str = r#"<View version="0.1" local={{ name: "", note: "", n: 2, runs: 0, last: null }}>
  <TextField bind={local.name} label="Name" onChange={set(local.runs, local.runs + 1); set(local.last, event)} />
  <TextArea bind={local.note} label="Note" minLength={3} onChange={set(local.runs, local.runs + 1); set(local.last, event)} />
  <Slider bind={local.n} min={0} max={10} onChange={set(local.runs, local.runs + 1); set(local.last, event)} />
</View>"#;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn of(src: &'static str) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let (h, pane) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(720.), px(600.)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| {
                        cx.new(|_| {
                            ViewPane::with_host(
                                src,
                                Rc::new(DenyAll),
                                MemoryStore::handle(),
                                Limits::default(),
                            )
                        })
                    },
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane };
        s.frames();
        s
    }

    fn frames(&mut self) {
        for _ in 0..3 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    fn window(&mut self, act: impl FnOnce(&mut ui::Window, &mut ui::App)) {
        self.cx
            .update_window(self.h, |_, window, cx| act(window, cx))
            .expect("window");
        self.frames();
    }

    fn local(&mut self, field: &str) -> Value {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).runtime().get(&["local".into(), field.into()]))
    }

    /// Type `text` into the first element with this tag, as the editor's change event does.
    fn write(&mut self, tag: &'static str, text: &'static str) {
        let pane = self.pane.clone();
        self.window(move |window, cx| {
            let p = pane.read(cx);
            let id = p.find(tag).expect("node");
            if tag == "TextArea" {
                let area = p.text_area(id).expect("area");
                area.update(cx, |s, cx| {
                    s.set_value(text, window, cx);
                    cx.emit(InputEvent::Change);
                });
            } else {
                let input = p.input(id).expect("input");
                input.update(cx, |s, cx| {
                    s.set_value(text, window, cx);
                    cx.emit(InputEvent::Change);
                });
            }
        });
    }
}

/// A view with this `local` record and body draws in light and in dark with no diagnostic and
/// no frame cut short.
fn draws_clean(local: &str, body: &str) {
    let src = format!("<View version=\"0.1\" local={{{{ {local} }}}}>\n{body}\n</View>");
    for dark in [false, true] {
        let mut s = theme_support::Shown::new(&src, dark);
        assert!(s.codes().is_empty(), "{body}: {:?}", s.codes());
        assert!(!s.truncated(), "{body}: frame cut short");
    }
}

/// Typing in a `TextField` stores the text and then runs `onChange` with it as `event`.
fn a_text_field_runs_on_change_with_the_new_text() {
    let mut s = Shown::of(FIELDS);
    s.write("TextField", "Ada");
    assert_eq!(s.local("name"), Value::Str("Ada".into()));
    assert_eq!(s.local("runs"), Value::Num(1.0));
    assert_eq!(s.local("last"), Value::Str("Ada".into()));
}

/// Typing in a `TextArea` stores the text and then runs `onChange` with it as `event`; text
/// shorter than `minLength` is still stored, as only a `Form` checks the length.
fn a_text_area_runs_on_change_with_the_new_text() {
    let mut s = Shown::of(FIELDS);
    s.write("TextArea", "ok");
    assert_eq!(s.local("note"), Value::Str("ok".into()));
    assert_eq!(s.local("runs"), Value::Num(1.0));
    assert_eq!(s.local("last"), Value::Str("ok".into()));
}

/// Moving a `Slider` stores the number and runs `onChange` once per new value; the same
/// value again runs nothing.
fn a_slider_runs_on_change_once_per_new_value() {
    let mut s = Shown::of(FIELDS);
    let pane = s.pane.clone();
    let slider = s.cx.update(|cx| {
        let p = pane.read(cx);
        p.slider(p.find("Slider").expect("slider"))
            .expect("slider state")
    });
    for _ in 0..2 {
        let slider = slider.clone();
        s.window(move |window, cx| {
            slider.update(cx, |st, cx| {
                st.set_value(7.0, window, cx);
                cx.emit(SliderEvent::Change(SliderValue::Single(7.0)));
            });
        });
    }
    assert_eq!(s.local("n"), Value::Num(7.0));
    assert_eq!(s.local("runs"), Value::Num(1.0));
    assert_eq!(s.local("last"), Value::Num(7.0));
}

/// The props of the controls that no corpus view uses draw with no diagnostic.
fn rarely_used_control_props_draw_clean() {
    let local = r#"s: "", n: 1, b: false, d: null, c: "a", r: 2"#;
    for body in [
        r#"<NumberInput bind={local.n} label="Seats" description="How many seats" disabled />"#,
        r#"<Switch bind={local.b} label="On" error="Turn this on" />"#,
        r#"<Switch bind={local.b} label="On" error={local.s} />"#,
        r#"<Slider bind={local.n} min={0} max={5} disabled />"#,
        r#"<Select bind={local.c} options={["a", "b"]} disabled />"#,
        r#"<SegmentedControl bind={local.c} options={["a", "b"]} disabled error="Pick one" />"#,
        r#"<DatePicker bind={local.d} placeholder="Pick a day" disabled />"#,
        r#"<RadioGroup bind={local.c} options={["a", "b"]} description="One of two" error="Pick one" />"#,
        r#"<Rating bind={local.r} disabled />"#,
        r#"<TextArea bind={local.s} minLength={3} />"#,
    ] {
        draws_clean(local, body);
    }
}

/// The layout and overlay props that no corpus view uses draw with no diagnostic.
fn rarely_used_layout_and_overlay_props_draw_clean() {
    for body in [
        r#"<Row wrap><Badge>a</Badge><Badge>b</Badge></Row>"#,
        r#"<Col justify="between"><Text>a</Text><Text>b</Text></Col>"#,
        r#"<Col justify="end"><Text>a</Text></Col>"#,
        r#"<Row><Text>a</Text><Divider vertical /><Text>b</Text></Row>"#,
        r#"<Tabs bind={local.t} onChange={set(local.n, event)}><Tab label="A" value="a"><Text>a</Text></Tab><Tab label="B" value="b"><Text>b</Text></Tab></Tabs>"#,
        r#"<Popover label="More" size="sm"><Text>inside</Text></Popover>"#,
        r#"<Popover label="More" size="lg"><Text>inside</Text></Popover>"#,
        r#"<Menu label="Actions" disabled><MenuItem label="Copy" onClick={set(local.n, 1)} /></Menu>"#,
        r#"<Row><Spinner size="sm" /><Spinner size="md" /><Spinner size="lg" /></Row>"#,
        r#"<Text class="truncate">A long line that is cut to one line with an ellipsis at its end</Text>"#,
    ] {
        draws_clean(r#"t: "a", n: null"#, body);
    }
}

fn main() {
    runner::run(
        "changes",
        &[
            (
                "a_text_field_runs_on_change_with_the_new_text",
                a_text_field_runs_on_change_with_the_new_text,
            ),
            (
                "a_text_area_runs_on_change_with_the_new_text",
                a_text_area_runs_on_change_with_the_new_text,
            ),
            (
                "a_slider_runs_on_change_once_per_new_value",
                a_slider_runs_on_change_once_per_new_value,
            ),
            (
                "rarely_used_control_props_draw_clean",
                rarely_used_control_props_draw_clean,
            ),
            (
                "rarely_used_layout_and_overlay_props_draw_clean",
                rarely_used_layout_and_overlay_props_draw_clean,
            ),
        ],
    );
}
