// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for the renderer: live bindings, scopes across viewers, state that
//! survives edits and streaming, and the render-time limit.
//!
//! The UI platform must be created on the main thread (macOS insists), so this file has its
//! own `main` that runs the tests one after another there instead of on harness threads.

use std::{cell::Cell, rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets,
    component::{
        input::InputEvent,
        slider::{SliderEvent, SliderValue},
    },
    point, px, size,
    test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::{FrameClock, ViewPane};
use views_ir::{Edit, Limits};
use views_runtime::{DenyAll, FixtureHost, Frame, MemoryStore, SharedHandle};

const CALC: &str = r#"<View version="0.1" shared={{ seats: 25, price: 49 }} local={{ clicks: 0 }}>
  <Col class="gap-3 p-4">
    <Heading>Seat cost calculator</Heading>
    <Slider bind={shared.seats} min={1} max={500} />
    <TextField bind={local.note} placeholder="Note" />
    <Stat label="Annual cost" value={currency(shared.seats * shared.price * 12)} />
    <Text>Clicks: {local.clicks}</Text>
    <Button onClick={set(shared.price, shared.price + 1); set(local.clicks, local.clicks + 1)}>Raise price</Button>
  </Col>
</View>"#;

fn context() -> HeadlessAppContext {
    let mut cx = HeadlessAppContext::with_platform(
        ui::platform::current_platform(true).text_system(),
        Arc::new(AllAssets),
        ui::platform::current_headless_renderer,
    );
    cx.update(ui::init);
    cx
}

fn open(cx: &mut HeadlessAppContext, pane: ViewPane) -> (AnyWindowHandle, Entity<ViewPane>) {
    let (h, e) = cx
        .update(|cx| {
            ui::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: Default::default(),
                        size: size(px(720.), px(900.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| pane),
            )
        })
        .expect("window");
    frame(cx, h);
    (h, e)
}

fn frame(cx: &mut HeadlessAppContext, h: AnyWindowHandle) {
    cx.update_window(h, |_, window, cx| window.render_frame(cx))
        .expect("frame");
}

fn shown(cx: &mut HeadlessAppContext, pane: &Entity<ViewPane>, tag: &str) -> String {
    cx.update(|cx| {
        let p = pane.read(cx);
        p.find(tag)
            .and_then(|id| p.shown(id))
            .unwrap_or_default()
            .to_string()
    })
}

fn pane_with(store: SharedHandle) -> ViewPane {
    ViewPane::with_host(CALC, Rc::new(DenyAll), store, Limits::default())
}

fn moving_the_slider_updates_the_stat_in_the_same_frame() {
    let mut cx = context();
    let (h, pane) = open(&mut cx, ViewPane::new(CALC));
    assert_eq!(shown(&mut cx, &pane, "Stat"), "$14,700.00");
    let slider = cx.update(|cx| {
        let p = pane.read(cx);
        p.slider(p.find("Slider").expect("slider"))
            .expect("slider state")
    });
    cx.update_window(h, |_, window, cx| {
        slider.update(cx, |s, cx| {
            s.set_value(200.0, window, cx);
            cx.emit(SliderEvent::Change(SliderValue::Single(200.0)));
        });
    })
    .expect("drag");
    frame(&mut cx, h);
    // `shown` is rebuilt every frame, so both values come from the same frame.
    assert_eq!(shown(&mut cx, &pane, "Slider"), "200");
    assert_eq!(shown(&mut cx, &pane, "Stat"), "$117,600.00");
    let seats = cx.update(|cx| {
        pane.read(cx)
            .runtime()
            .get(&["shared".into(), "seats".into()])
    });
    assert_eq!(seats, Value::Num(200.0));
}

fn local_is_per_viewer_and_shared_is_common() {
    let mut cx = context();
    let store = MemoryStore::handle();
    let (ha, a) = open(&mut cx, pane_with(store.clone()));
    let (hb, b) = open(&mut cx, pane_with(store.clone()));
    cx.update(|cx| {
        a.update(cx, |p, cx| {
            let id = p.find("Button").expect("button");
            p.runtime()
                .dispatch(id, "onClick", &Frame::root(), Value::Null);
            cx.notify();
        })
    });
    frame(&mut cx, ha);
    cx.update(|cx| b.update(cx, |_, cx| cx.notify()));
    frame(&mut cx, hb);
    assert_eq!(shown(&mut cx, &a, "Stat"), "$15,000.00");
    assert_eq!(
        shown(&mut cx, &b, "Stat"),
        "$15,000.00",
        "shared reaches the other viewer"
    );
    assert_eq!(shown(&mut cx, &a, "Text"), "Clicks: 1");
    assert_eq!(
        shown(&mut cx, &b, "Text"),
        "Clicks: 0",
        "local stays with its viewer"
    );
}

fn component_state_survives_an_edit_elsewhere() {
    let mut cx = context();
    let (h, pane) = open(&mut cx, ViewPane::new(CALC));
    let (input, slider) = cx.update(|cx| {
        let p = pane.read(cx);
        (
            p.input(p.find("TextField").expect("field")).expect("input"),
            p.slider(p.find("Slider").expect("s")).expect("slider"),
        )
    });
    // Typing: the input changes and emits its change event.
    cx.update_window(h, |_, window, cx| {
        input.update(cx, |s, cx| {
            s.set_value("draft text", window, cx);
            cx.emit(InputEvent::Change);
        })
    })
    .expect("type");
    frame(&mut cx, h);
    let count = cx.update(|cx| pane.read(cx).state_count());
    let patches = cx
        .update(|cx| {
            pane.update(cx, |p, cx| {
                p.apply_edits(
                    &[Edit {
                        find: "Seat cost calculator".into(),
                        replace: "Seat pricing".into(),
                    }],
                    cx,
                )
            })
        })
        .expect("edit");
    assert_eq!(patches.iter().filter(|p| p.is_visible()).count(), 1);
    frame(&mut cx, h);
    let (input2, slider2, count2) = cx.update(|cx| {
        let p = pane.read(cx);
        (
            p.input(p.find("TextField").expect("f")).expect("i"),
            p.slider(p.find("Slider").expect("s")).expect("s"),
            p.state_count(),
        )
    });
    assert_eq!(
        input.entity_id(),
        input2.entity_id(),
        "the text field keeps its state entity"
    );
    assert_eq!(
        slider.entity_id(),
        slider2.entity_id(),
        "the slider keeps its state entity"
    );
    assert_eq!(count, count2);
    assert_eq!(
        cx.update(|cx| input2.read(cx).value().to_string()),
        "draft text"
    );
    assert_eq!(shown(&mut cx, &pane, "Heading"), "Seat pricing");
}

fn every_streamed_prefix_renders() {
    let mut cx = context();
    let (h, pane) = open(&mut cx, ViewPane::new(""));
    let mut ids = Vec::new();
    for chunk in CALC.as_bytes().chunks(5) {
        let s = std::str::from_utf8(chunk).expect("ascii");
        cx.update(|cx| pane.update(cx, |p, cx| p.append(s, cx)));
        frame(&mut cx, h);
        if let Some(id) = cx.update(|cx| pane.read(cx).find("Slider")) {
            ids.push(id);
        }
    }
    assert!(
        ids.windows(2).all(|w| w[0] == w[1]),
        "the slider keeps one ID while streaming"
    );
    assert_eq!(shown(&mut cx, &pane, "Stat"), "$14,700.00");
    assert!(cx.update(|cx| pane.read(cx).diagnostics().is_empty()));
}

struct FakeClock(Rc<Cell<u64>>);

impl FrameClock for FakeClock {
    fn start(&mut self) {
        self.0.set(0);
    }

    fn elapsed_us(&self) -> u64 {
        // Every check costs a millisecond of pretend time.
        self.0.set(self.0.get() + 1_000);
        self.0.get()
    }
}

fn the_render_time_limit_cuts_a_slow_view() {
    let mut cx = context();
    let src = format!(
        "<View version=\"0.1\">{}</View>",
        "<Text>row</Text>".repeat(40)
    );
    let mut pane = ViewPane::with_host(
        &src,
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits {
            max_render_us: 8_000,
            ..Limits::default()
        },
    );
    pane.set_clock(Box::new(FakeClock(Rc::new(Cell::new(0)))));
    let (_, pane) = open(&mut cx, pane);
    let (truncated, drawn) = cx.update(|cx| {
        let p = pane.read(cx);
        let doc_texts = p
            .runtime()
            .doc()
            .nodes
            .values()
            .filter(|n| n.is("Text"))
            .count();
        let drawn = p
            .runtime()
            .doc()
            .nodes
            .values()
            .filter(|n| n.is("Text") && p.shown(n.id).is_some())
            .count();
        assert_eq!(doc_texts, 40);
        (p.truncated(), drawn)
    });
    assert!(truncated);
    assert!(drawn < 10, "drew {drawn} of 40 before the budget ran out");
}

fn an_unknown_tag_is_a_visible_placeholder() {
    let mut cx = context();
    let (_, pane) = open(
        &mut cx,
        ViewPane::new("<View version=\"0.1\"><Hologram>hi</Hologram><Text>after</Text></View>"),
    );
    assert_eq!(shown(&mut cx, &pane, "Text"), "after");
    let codes: Vec<String> = cx.update(|cx| {
        pane.read(cx)
            .diagnostics()
            .into_iter()
            .map(|d| d.code)
            .collect()
    });
    assert!(codes.contains(&"unknown-component".to_string()));
}

/// A formula that does not parse is found by the validator and by the runtime; the pane lists
/// it once, with the validator's hint, whether it stops early or is wrong.
fn a_syntax_error_is_listed_once() {
    for formula in ["local.n +", "local.n 1"] {
        let mut cx = context();
        let src =
            format!("<View version=\"0.1\" local={{{{ n: 1 }}}}><Text>{{{formula}}}</Text></View>");
        let (_, pane) = open(&mut cx, ViewPane::new(&src));
        let _ = shown(&mut cx, &pane, "Text");
        let d = cx.update(|cx| pane.read(cx).diagnostics());
        let syntax: Vec<_> = d.iter().filter(|d| d.code == "expr-syntax").collect();
        assert_eq!(syntax.len(), 1, "{formula}: {d:?}");
        assert!(syntax[0].hint.is_some(), "{formula}: {d:?}");
    }
}

struct Recorder(Rc<std::cell::RefCell<Vec<views_gpui::SlotRequest>>>);

impl views_gpui::SlotContent for Recorder {
    fn element(
        &mut self,
        req: &views_gpui::SlotRequest,
        _: &mut ui::Window,
        _: &mut ui::App,
    ) -> Option<ui::AnyElement> {
        use ui::{IntoElement, ParentElement};
        self.0.borrow_mut().push(req.clone());
        Some(ui::div().child("host content").into_any_element())
    }
}

fn the_host_draws_granted_slots_and_keeps_them_across_edits() {
    let src = r#"<View version="0.1"><Text>Title</Text><Slot name="notes" /><Slot name="secret" /></View>"#;
    let mut cx = context();
    let host = Rc::new(views_runtime::FixtureHost::default().with_slot("notes"));
    let mut pane = ViewPane::with_host(src, host, MemoryStore::handle(), Limits::default());
    let calls = Rc::new(std::cell::RefCell::new(Vec::new()));
    pane.set_slot_content(Box::new(Recorder(calls.clone())));
    let (h, pane) = open(&mut cx, pane);
    let first = calls
        .borrow()
        .last()
        .cloned()
        .expect("the host drew the slot");
    assert_eq!(first.name, "notes");
    assert!(
        calls.borrow().iter().all(|r| r == &first),
        "a denied slot is never handed to the host"
    );
    let shown_slots = cx.update(|cx| pane.read(cx).slots_shown().to_vec());
    assert_eq!(shown_slots, vec![first.clone()]);
    let codes: Vec<String> = cx.update(|cx| {
        pane.read(cx)
            .diagnostics()
            .into_iter()
            .map(|d| d.code)
            .collect()
    });
    assert!(codes.contains(&"host-denied".to_string()));
    cx.update(|cx| {
        pane.update(cx, |p, cx| {
            let edit = Edit {
                find: "<Text>Title</Text>".into(),
                replace: "<Text>Renamed</Text>".into(),
            };
            p.apply_edits(&[edit], cx).expect("edit");
        })
    });
    frame(&mut cx, h);
    let after = calls.borrow().last().cloned().expect("drawn again");
    assert_eq!(
        after, first,
        "the slot keeps its identity across an edit elsewhere"
    );
}

/// The tests, in the order they run.
const TESTS: &[(&str, fn())] = &[
    (
        "pictures_come_from_the_host_or_show_their_alt_text",
        pictures_come_from_the_host_or_show_their_alt_text,
    ),
    (
        "a_link_inside_a_sentence_takes_the_pointer_and_the_click",
        a_link_inside_a_sentence_takes_the_pointer_and_the_click,
    ),
    (
        "moving_the_slider_updates_the_stat_in_the_same_frame",
        moving_the_slider_updates_the_stat_in_the_same_frame,
    ),
    (
        "local_is_per_viewer_and_shared_is_common",
        local_is_per_viewer_and_shared_is_common,
    ),
    (
        "component_state_survives_an_edit_elsewhere",
        component_state_survives_an_edit_elsewhere,
    ),
    (
        "every_streamed_prefix_renders",
        every_streamed_prefix_renders,
    ),
    (
        "the_render_time_limit_cuts_a_slow_view",
        the_render_time_limit_cuts_a_slow_view,
    ),
    (
        "an_unknown_tag_is_a_visible_placeholder",
        an_unknown_tag_is_a_visible_placeholder,
    ),
    (
        "a_syntax_error_is_listed_once",
        a_syntax_error_is_listed_once,
    ),
    (
        "the_host_draws_granted_slots_and_keeps_them_across_edits",
        the_host_draws_granted_slots_and_keeps_them_across_edits,
    ),
];

/// Runs every test whose name contains the first non-flag argument, like the standard harness.
fn a_link_inside_a_sentence_takes_the_pointer_and_the_click() {
    const SRC: &str = r#"<View version="0.1" local={{ n: 0 }}>
  <Text><Link onClick={set(local.n, local.n + 1)}>Open the terms</Link> and <Link to="doc:9"><Em>read</Em> on</Link>, opened <Strong>{local.n}</Strong></Text>
</View>"#;
    let mut cx = context();
    let host = Rc::new(FixtureHost::default());
    let pane = ViewPane::with_host(SRC, host.clone(), MemoryStore::handle(), Limits::default());
    let (h, pane) = open(&mut cx, pane);
    assert_eq!(
        shown(&mut cx, &pane, "Text"),
        "Open the terms and read on, opened 0"
    );
    let links: Vec<_> = cx.update(|cx| {
        let p = pane.read(cx);
        let doc = p.runtime().doc();
        doc.preorder()
            .into_iter()
            .filter(|id| doc.nodes[id].is("Link"))
            .collect()
    });
    // The view pads its content by four steps; the sentence starts right after.
    let mut click = |x: f32| {
        let at = point(px(x), px(28.));
        cx.update_window(h, |_, window, cx| window.drag(at, at, cx))
            .expect("click");
        frame(&mut cx, h);
        cx.update(|cx| pane.read(cx).hovered_link())
    };
    assert_eq!(
        click(40.),
        Some(links[0]),
        "the pointer is over the first link"
    );
    // Walk right, clicking, until the second link is under the pointer.
    let (mut x, mut first) = (40., 1.0);
    loop {
        x += 6.;
        assert!(x < 400., "the second link was never under the pointer");
        match click(x) {
            l if l == Some(links[0]) => first += 1.0,
            l if l == Some(links[1]) => break,
            l => assert_eq!(l, None, "the text between the links is no link"),
        }
    }
    // Far to the right there is no link: nothing is hovered and nothing more happens.
    assert_eq!(click(700.), None);
    assert_eq!(host.opened.borrow().as_slice(), ["doc:9"]);
    let n = cx.update(|cx| pane.read(cx).runtime().get(&["local".into(), "n".into()]));
    assert_eq!(n, Value::Num(first), "one count for each click on the link");
    assert!(
        first >= 2.0 && x > 100.,
        "clicked {first} times, reached {x}"
    );
    assert_eq!(
        shown(&mut cx, &pane, "Text"),
        format!("Open the terms and read on, opened {first}")
    );
}

fn pictures_come_from_the_host_or_show_their_alt_text() {
    const SRC: &str = r#"<View version="0.1">
  <Image asset="harbour" alt="Harbour" ratio="4/3" />
  <Image asset="private-map" alt="Map" />
  <Image asset="not-a-picture" alt="Notes" height="sm" />
  <Avatar name="Ada Lovelace" asset="portrait-ada" />
</View>"#;
    let mut cx = context();
    let host = Rc::new(views_gpui::fixtures::host());
    let pane = ViewPane::with_host(SRC, host, MemoryStore::handle(), Limits::default());
    let (h, pane) = open(&mut cx, pane);
    cx.run_until_parked();
    frame(&mut cx, h);
    let (shown, codes): (Vec<String>, Vec<String>) = cx.update(|cx| {
        let p = pane.read(cx);
        let doc = p.runtime().doc();
        let shown = doc
            .preorder()
            .into_iter()
            .filter(|id| doc.nodes[id].is("Image"))
            .map(|id| p.shown(id).unwrap_or_default().to_string())
            .collect();
        (shown, p.diagnostics().into_iter().map(|d| d.code).collect())
    });
    assert_eq!(
        shown,
        ["image: Harbour", "no image: Map", "no image: Notes"]
    );
    assert_eq!(codes, ["host-denied"], "only the image the host withheld");
}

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
