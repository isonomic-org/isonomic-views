// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for what the pointer shows: the hand over everything a reader can press,
//! the arrow over what is disabled, the text cursor over text fields and selectable text, and
//! the hover and pressed look of a link in a sentence, from the link tokens.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::sync::Arc;

use ui::{
    AnyWindowHandle, AppContext, Bounds, CursorStyle, ElementId, Entity, HeadlessAppContext,
    Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput,
    Point, Role, WindowBounds, WindowOptions,
    assets::AllAssets,
    base::TextSelection,
    point, px, size,
    test::{TestQueryExt, TestWindowExt},
};
use views_expr::Value;
use views_gpui::{LinkLook, ViewPane};
use views_ir::NodeId;
use views_runtime::Frame;

const SRC: &str = r#"<View version="0.1" local={{ on: false, seg: "x", plan: "m", n: 0 }}>
  <Text>See <Link onClick={set(local.n, 3)}>the terms</Link> now.</Text>
  <Button onClick={set(local.n, 1)}>Save</Button>
  <Button disabled>Locked</Button>
  <Link onClick={set(local.n, 2)}>Terms</Link>
  <Checkbox bind={local.on} label="Remember me" />
  <Checkbox bind={local.on} label="Locked" disabled />
  <Switch bind={local.on} label="Alerts" />
  <Switch bind={local.on} label="Locked" disabled />
  <SegmentedControl bind={local.seg} options={["x", "y"]} />
  <SegmentedControl bind={local.seg} options={["x", "y"]} disabled />
  <RadioGroup bind={local.plan} options={["m", "y"]} />
  <RadioGroup bind={local.plan} options={["m", "y"]} disabled />
  <Tabs><Tab label="One"><Text>1</Text></Tab><Tab label="Two"><Text>2</Text></Tab></Tabs>
  <Accordion><Section title="More"><Text>m</Text></Section></Accordion>
  <Menu label="Actions"><MenuItem label="Rename" /></Menu>
  <Popover label="Info"><Text>p</Text></Popover>
  <Text lines={1} expandable>A long text that goes on and on and on and on and on and on and on and on and on and on and on and on and on and on and on and on and on and on and on and on.</Text>
</View>"#;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn new() -> Self {
        Self::with(SRC)
    }

    fn with(src: &'static str) -> Self {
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
                            size: size(px(720.), px(1200.)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| ViewPane::new(src)),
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

    fn send(&mut self, input: PlatformInput) {
        self.cx
            .update_window(self.h, |_, window, cx| {
                window.dispatch_event(input, cx);
            })
            .expect("event");
        self.frames();
    }

    fn move_to(&mut self, position: Point<Pixels>, pressed_button: Option<MouseButton>) {
        self.send(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            pressed_button,
            modifiers: Modifiers::default(),
        }));
    }

    fn down(&mut self, position: Point<Pixels>) {
        self.send(PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }));
    }

    fn up(&mut self, position: Point<Pixels>) {
        self.send(PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::default(),
            click_count: 1,
        }));
    }

    fn node(&mut self, tag: &str, nth: usize) -> NodeId {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let doc = pane.read(cx).runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == tag)
                .nth(nth)
                .expect("node")
        })
    }

    fn eid(&mut self, tag: &str, nth: usize) -> ElementId {
        let id = self.node(tag, nth);
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).opener_id(id, &Frame::root()))
    }

    /// The cursor element `id` asks for, or the one its part `part` asks for.
    fn cursor(&mut self, id: ElementId, part: Option<ElementId>) -> Option<CursorStyle> {
        self.cx
            .update_window(self.h, |_, window, _| match part {
                Some(p) => window.within(id).find(p).cursor(),
                None => window.find(id).cursor(),
            })
            .expect("window")
    }

    fn bounds(&mut self, id: ElementId) -> Bounds<Pixels> {
        self.cx
            .update_window(self.h, |_, window, _| window.find(id).bounds())
            .expect("window")
    }

    fn look(&mut self, link: NodeId) -> LinkLook {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).link_look(link))
    }

    fn n(&mut self) -> Value {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).runtime().get(&["local".into(), "n".into()]))
    }
}

const HAND: Option<CursorStyle> = Some(CursorStyle::PointingHand);
const IBEAM: Option<CursorStyle> = Some(CursorStyle::IBeam);
const ARROW: Option<CursorStyle> = Some(CursorStyle::Arrow);

fn every_control_a_reader_presses_shows_the_hand() {
    let mut s = Shown::new();
    for (tag, nth) in [
        ("Button", 0),
        ("Link", 1),
        ("Checkbox", 0),
        ("Switch", 0),
        ("Menu", 0),
        ("Popover", 0),
    ] {
        let id = s.eid(tag, nth);
        assert_eq!(s.cursor(id, None), HAND, "{tag} {nth}");
    }
    // Controls made of parts: each part is pressed on its own.
    for (tag, parts) in [("SegmentedControl", 2), ("RadioGroup", 2), ("Tabs", 2)] {
        for part in 0..parts {
            let id = s.eid(tag, 0);
            let p = ElementId::from(part);
            assert_eq!(s.cursor(id, Some(p)), HAND, "{tag} part {part}");
        }
    }
    let id = s.eid("Accordion", 0);
    let trigger = ElementId::NamedInteger("trigger".into(), 0);
    assert_eq!(s.cursor(id, Some(trigger)), HAND, "accordion header");
    // The link under a cut text that opens the rest.
    let pane = s.pane.clone();
    let texts = (0..)
        .find(|i| {
            let id = s.node("Text", *i);
            s.cx.update(|cx| pane.read(cx).runtime().has(id, "expandable"))
        })
        .expect("the cut text");
    let ElementId::Name(base) = s.eid("Text", texts) else {
        panic!("a named id")
    };
    let more = ElementId::Name(format!("{base}-more").into());
    assert_eq!(s.cursor(more, None), HAND, "show more");
}

fn a_disabled_control_shows_the_arrow() {
    let mut s = Shown::new();
    for (tag, nth) in [("Button", 1), ("Checkbox", 1), ("Switch", 1)] {
        let id = s.eid(tag, nth);
        assert_eq!(s.cursor(id, None), ARROW, "{tag} {nth}");
    }
    for tag in ["RadioGroup", "SegmentedControl"] {
        for part in 0..2 {
            let id = s.eid(tag, 1);
            let p = ElementId::from(part);
            assert_eq!(s.cursor(id, Some(p)), ARROW, "disabled {tag} {part}");
        }
    }
}

/// A point on the first line of the sentence, `x` pixels from its left edge.
fn on_line(b: Bounds<Pixels>, x: f32) -> Point<Pixels> {
    point(b.origin.x + px(x), b.origin.y + px(8.))
}

fn a_link_in_a_sentence_lights_under_the_pointer_and_darkens_when_pressed() {
    let mut s = Shown::new();
    let para = s.eid("Text", 0);
    let link = s.node("Link", 0);
    let b = s.bounds(para.clone());
    assert_eq!(s.look(link), LinkLook::Rest);
    assert_eq!(
        s.cursor(para.clone(), None),
        None,
        "no hand away from the link"
    );
    // Walk along the line until the pointer is over the link.
    let at = (0..60)
        .map(|i| on_line(b, 4. + i as f32 * 4.))
        .find(|p| {
            s.move_to(*p, None);
            s.look(link) == LinkLook::Hover
        })
        .expect("the pointer reaches the link");
    assert_eq!(s.cursor(para.clone(), None), HAND, "the hand over the link");
    s.down(at);
    assert_eq!(s.look(link), LinkLook::Pressed);
    s.up(at);
    assert_eq!(s.look(link), LinkLook::Hover, "back to the hover look");
    assert_eq!(s.n(), Value::Num(3.0), "the press followed the link");
    // Off the link, at the start of the sentence: the rest look and no hand.
    s.move_to(on_line(b, 1.), None);
    assert_eq!(s.look(link), LinkLook::Rest);
    assert_eq!(s.cursor(para.clone(), None), None);
    // Pressed and dragged off the link: it is no longer drawn pressed, and the release
    // away from it follows nothing.
    s.move_to(at, None);
    s.down(at);
    let away = on_line(b, 1.);
    s.move_to(away, Some(MouseButton::Left));
    assert_eq!(s.look(link), LinkLook::Rest);
    s.up(away);
    assert_eq!(s.n(), Value::Num(3.0));
}

const FIELDS: &str = r#"<View version="0.1" local={{ t: "", p: "", a: "", k: 1, tags: [], code: "" }}>
  <TextField bind={local.t} label="Name" />
  <TextField bind={local.p} label="Secret" type="password" />
  <TextArea bind={local.a} label="Note" />
  <NumberInput bind={local.k} label="Seats" />
  <TagInput bind={local.tags} label="Tags" />
  <CodeInput bind={local.code} label="Code" length={4} />
  <TextField bind={local.t} label="Off" disabled />
  <CodeInput bind={local.code} label="Locked code" length={4} disabled />
</View>"#;

/// Every field that takes typed text shows the text cursor; a disabled one keeps the arrow.
fn text_fields_show_the_text_cursor() {
    let mut s = Shown::with(FIELDS);
    let fields: Vec<_> =
        s.cx.update_window(s.h, |_, window, _| {
            window
                .elements()
                .into_iter()
                .filter(|e| {
                    matches!(
                        e.role(),
                        Some(Role::TextInput | Role::PasswordInput | Role::MultilineTextInput)
                    )
                })
                .map(|e| (e.label().map(str::to_string), e.cursor()))
                .collect()
        })
        .expect("window");
    // The number field's own input carries no name; the box of a code asks for no cursor
    // itself, the row around it does (below).
    let mut names: Vec<_> = fields
        .iter()
        .map(|f| f.0.as_deref().unwrap_or(""))
        .collect();
    names.sort();
    let want = [
        "",
        "Code",
        "Locked code",
        "Name",
        "Note",
        "Off",
        "Secret",
        "Tags",
    ];
    assert_eq!(names, want, "{fields:?}");
    for (label, cursor) in &fields {
        match label.as_deref() {
            Some("Code" | "Locked code") => {}
            Some("Off") => assert_ne!(*cursor, IBEAM, "a disabled field"),
            _ => assert_eq!(*cursor, IBEAM, "{label:?}"),
        }
    }
    // A code's boxes are drawn in a row that asks for the text cursor while it takes digits.
    let mut row = |nth| {
        let ElementId::Name(v) = s.eid("CodeInput", nth) else {
            panic!("a named id")
        };
        ElementId::Name(format!("code{}", &v[1..]).into())
    };
    let (code, locked) = (row(0), row(1));
    assert_eq!(s.cursor(code, None), IBEAM, "the code's boxes");
    assert_eq!(s.cursor(locked, None), None, "a disabled code");
}

/// The bands of the window, top to bottom, where a press starts a text selection. Over
/// them the text asks for the text cursor, where it paints (`select.rs`).
fn selectable_bands(src: &'static str) -> usize {
    let mut s = Shown::with(src);
    let (mut bands, mut was) = (0, false);
    for y in (0..200).step_by(2) {
        let p = point(px(20.), px(y as f32));
        s.move_to(p, None);
        let on =
            s.cx.update_window(s.h, |_, window, cx| {
                TextSelection::is_selectable_at(p, window, cx)
            })
            .expect("window");
        bands += usize::from(on && !was);
        was = on;
    }
    bands
}

/// Selectable text takes a press, under the text cursor; text that opted out does not.
fn selectable_text_takes_a_press_and_opted_out_text_does_not() {
    let all = selectable_bands(
        r#"<View version="0.1"><Text>One line</Text><Text>Two line</Text><Text>Three</Text></View>"#,
    );
    assert_eq!(all, 3);
    let one = selectable_bands(
        r#"<View version="0.1"><Text class="select-none">One line</Text><Text>Two line</Text><Col class="select-none"><Text>Three</Text></Col></View>"#,
    );
    assert_eq!(one, 1);
}

/// A link in a sentence is drawn from the link tokens: the rest colour, then steps towards
/// the background under the pointer and further pressed, as the library's own link fades. The
/// steps are opaque, because a highlight's colour is blended onto the text colour, and the
/// link token may be the text colour itself. The underline is fainter at rest.
fn link_tokens_step_by_alpha() {
    let mut s = Shown::new();
    let t = s.cx.update(|cx| views_gpui::style::tokens(cx));
    let rgb = |c: ui::Hsla| {
        let c = c.to_rgb();
        [c.r, c.g, c.b]
    };
    let gap = |a: ui::Hsla, b: ui::Hsla| {
        let (a, b) = (rgb(a), rgb(b));
        (0..3).map(|i| (a[i] - b[i]).abs()).sum::<f32>()
    };
    assert_eq!((t.link_hover.a, t.link_pressed.a), (1., 1.), "{t:?}");
    let (rest, hover, pressed) = (
        gap(t.link, t.background),
        gap(t.link_hover, t.background),
        gap(t.link_pressed, t.background),
    );
    assert!(
        rest > hover && hover > pressed && pressed > 0.,
        "distance from the background: rest {rest}, hover {hover}, pressed {pressed}"
    );
    assert!(t.link_rule.a < t.link.a, "the underline at rest is fainter");
}

fn main() {
    text_fields_show_the_text_cursor();
    selectable_text_takes_a_press_and_opted_out_text_does_not();
    link_tokens_step_by_alpha();
    every_control_a_reader_presses_shows_the_hand();
    a_disabled_control_shows_the_arrow();
    a_link_in_a_sentence_lights_under_the_pointer_and_darkens_when_pressed();
    println!("cursors: 6 passed");
}
