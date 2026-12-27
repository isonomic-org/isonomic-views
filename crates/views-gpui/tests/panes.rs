// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for `Toggle`, `ToggleGroup`, `Carousel`, `Split` and `Sheet`: what the
//! reader presses lands in the bound values, and the values drive what is drawn.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, ElementId, Entity, HeadlessAppContext, Role, WindowBounds,
    WindowOptions, assets::AllAssets, component::WindowExt, px, size, test::TestQueryExt,
    test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::Limits;
use views_runtime::{FixtureHost, Frame, MemoryStore};

const SRC: &str = r#"<View version="0.1" local={{ bold: false, align: "left", shown: 0, sizes: [50, 50], open: false, closed: 0 }}>
  <Toggle bind={local.bold} label="Bold" />
  <ToggleGroup bind={local.align} label="Align" required={true} options={["left", "center", "right"]} />
  <Carousel label="Slides" bind={local.shown}>
    <Text>One</Text>
    <Text>Two</Text>
    <Text>Three</Text>
  </Carousel>
  <Split bind={local.sizes}>
    <SplitPane label="List" min="xs"><Text>List</Text></SplitPane>
    <SplitPane label="Detail" min="xs"><Text>Detail</Text></SplitPane>
  </Split>
  <Button onClick={set(local.open, true)}>Filters</Button>
  <Sheet bind={local.open} title="Filters" onClose={set(local.closed, local.closed + 1)}>
    <Text>Inside</Text>
    <Button>Apply</Button>
  </Sheet>
</View>"#;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn new() -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let host = Rc::new(FixtureHost::default());
        let (h, pane) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(800.), px(900.)),
                        })),
                        focus: true,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| {
                        cx.new(|_| {
                            ViewPane::with_host(SRC, host, MemoryStore::handle(), Limits::default())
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
        for _ in 0..4 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    fn window<R>(&mut self, act: impl FnOnce(&mut ui::Window, &mut ui::App) -> R) -> R {
        let r = self
            .cx
            .update_window(self.h, |_, window, cx| act(window, cx))
            .expect("window");
        self.frames();
        r
    }

    fn id_of(&mut self, label: &str) -> ElementId {
        self.window(|window, _| {
            let el = window.find_by_label(label);
            el.path().last().cloned().expect("id")
        })
    }

    fn press(&mut self, label: &str) {
        let id = self.id_of(label);
        self.window(|window, cx| window.click(id, cx));
    }

    fn local(&mut self, field: &str) -> Value {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).runtime().get(&["local".into(), field.into()]))
    }

    fn set(&mut self, field: &str, v: Value) {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.runtime()
                    .set(&["local".into(), field.into()], v)
                    .expect("set");
                cx.notify();
            })
        });
        self.frames();
    }

    fn open_button(&mut self) {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                let rt = p.runtime();
                let button = p.find("Button").expect("button");
                rt.dispatch(button, "onClick", &Frame::root(), Value::Null);
                cx.notify();
            })
        });
        self.frames();
    }
}

fn a_toggle_writes_its_value_and_shows_it_pressed() {
    let mut s = Shown::new();
    s.press("Bold");
    assert_eq!(s.local("bold"), Value::Bool(true));
    s.press("Bold");
    assert_eq!(s.local("bold"), Value::Bool(false));
    s.set("bold", Value::Bool(true));
    s.press("Bold");
    assert_eq!(
        s.local("bold"),
        Value::Bool(false),
        "the value drives the face"
    );
}

fn a_required_toggle_group_keeps_one_pressed() {
    let mut s = Shown::new();
    s.press("center");
    assert_eq!(s.local("align"), Value::str("center"));
    s.press("center");
    assert_eq!(
        s.local("align"),
        Value::str("center"),
        "required keeps the last"
    );
    s.press("right");
    assert_eq!(s.local("align"), Value::str("right"));
}

fn a_split_handle_moves_with_the_keys() {
    let mut s = Shown::new();
    let handle = s.window(|window, _| {
        let all = window.find_all_by_role(Role::Splitter);
        assert_eq!(all.len(), 1, "one handle between two panes");
        all[0].path().last().cloned().expect("id")
    });
    s.window(|window, cx| window.click(handle.clone(), cx));
    s.window(|window, cx| window.press("right", cx));
    let sizes = s.local("sizes");
    assert_eq!(sizes, Value::list(vec![Value::Num(52.0), Value::Num(48.0)]));
    s.window(|window, cx| window.press("end", cx));
    let first = match s.local("sizes") {
        Value::List(l) => l[0].as_num().expect("number"),
        other => panic!("sizes are a list: {other:?}"),
    };
    assert!(
        first > 52.0 && first < 100.0,
        "the other pane keeps its minimum: {first}"
    );
}

fn a_carousel_follows_its_bound_index() {
    let mut s = Shown::new();
    let next = s.window(|window, _| {
        let all = window.elements();
        let next = all
            .iter()
            .find(|e| format!("{:?}", e.path().last()).contains("\"next\""))
            .expect("a next button");
        next.path().last().cloned().expect("id")
    });
    s.window(|window, cx| window.click(next.clone(), cx));
    assert_eq!(s.local("shown"), Value::Num(1.0), "moving writes the index");
    s.set("shown", Value::Num(2.0));
    // At the last slide, without `loop`, next stays there.
    s.window(|window, cx| window.click(next.clone(), cx));
    assert_eq!(s.local("shown"), Value::Num(2.0));
    // An index past the end is held at the last slide, and nothing breaks.
    s.set("shown", Value::Num(9.0));
    s.window(|window, cx| window.click(next, cx));
}

fn a_sheet_opens_from_its_value_and_closes_on_escape() {
    let mut s = Shown::new();
    let open = |s: &mut Shown| {
        let pane = s.pane.clone();
        s.cx.update(|cx| pane.read(cx).open_dialogs())
    };
    assert_eq!(open(&mut s), 0);
    s.open_button();
    assert_eq!(open(&mut s), 1);
    let window_dialog = s.window(|window, cx| window.has_active_dialog(cx));
    assert!(!window_dialog, "the pane draws a sheet itself");
    s.window(|window, cx| window.press("escape", cx));
    assert_eq!(s.local("open"), Value::Bool(false));
    assert_eq!(s.local("closed"), Value::Num(1.0));
    assert_eq!(open(&mut s), 0);
}

/// Given a `Button` inside an open `Sheet`, when drawn, then it keeps its natural width at the
/// start of the sheet, as it does in a `Dialog`, instead of stretching across it.
fn a_button_in_a_sheet_keeps_its_width() {
    let mut s = Shown::new();
    s.open_button();
    let b = s.window(|window, _| window.find_by_label("Apply").bounds());
    let w = f32::from(b.size.width);
    assert!(w > 0.0 && w < 200.0, "the button keeps its width, not {w}");
}

const TESTS: &[(&str, fn())] = &[
    (
        "a_toggle_writes_its_value_and_shows_it_pressed",
        a_toggle_writes_its_value_and_shows_it_pressed,
    ),
    (
        "a_required_toggle_group_keeps_one_pressed",
        a_required_toggle_group_keeps_one_pressed,
    ),
    (
        "a_split_handle_moves_with_the_keys",
        a_split_handle_moves_with_the_keys,
    ),
    (
        "a_carousel_follows_its_bound_index",
        a_carousel_follows_its_bound_index,
    ),
    (
        "a_sheet_opens_from_its_value_and_closes_on_escape",
        a_sheet_opens_from_its_value_and_closes_on_escape,
    ),
    (
        "a_button_in_a_sheet_keeps_its_width",
        a_button_in_a_sheet_keeps_its_width,
    ),
];

fn main() {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    let mut failed = Vec::new();
    let mut ran = 0;
    for (name, test) in TESTS {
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
