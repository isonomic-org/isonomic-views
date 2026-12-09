// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The hover and pressed looks of the controls, as drawn: a control looks different under
//! the pointer, and different again while the button is held on it, where the component
//! library draws those looks; a disabled control has no hover look; a link in a sentence is drawn lighter under the
//! pointer and lighter still pressed. The looks of the controls are the component library's;
//! the link's come from the link tokens.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::{Bounds, MouseButton, Pixels, Point, point, px};
use views_gpui::LinkLook;

fn view(body: &str) -> String {
    format!(
        "<View version=\"0.1\" local={{{{ on: false, seg: \"x\", plan: \"m\", n: 0 }}}}>{body}</View>"
    )
}

/// A digest of every pixel of the window as drawn now.
fn picture(s: &mut Shown) -> u64 {
    let img = s.cx.capture_screenshot(s.h).expect("capture");
    img.pixels().fold(17u64, |h, p| {
        h.wrapping_mul(1_000_003)
            .wrapping_add(u64::from(u32::from_le_bytes(p.0)))
    })
}

fn middle(b: Bounds<Pixels>) -> Point<Pixels> {
    point(
        b.origin.x + b.size.width / 2.,
        b.origin.y + b.size.height / 2.,
    )
}

/// A control on its own: its tag, its view, the part the pointer goes to (`None`: the
/// control itself), and which of its looks the component library draws: under the pointer,
/// and pressed (beyond the look it has once let go).
struct Control {
    tag: &'static str,
    body: &'static str,
    part: Option<u8>,
    hover: bool,
    pressed: bool,
}

const fn c(
    tag: &'static str,
    body: &'static str,
    part: Option<u8>,
    looks: (bool, bool),
) -> Control {
    Control {
        tag,
        body,
        part,
        hover: looks.0,
        pressed: looks.1,
    }
}

/// Today the library draws a switch and an accordion header the same under the pointer, and
/// a checkbox, segment, radio and tab the same pressed as under the pointer; a menu or
/// popover button opens on the press, so its pressed look is the open popup's. Those looks
/// are the library's to add; they are not asserted here.
const CONTROLS: &[Control] = &[
    c(
        "Button",
        "<Button onClick={set(local.n, 1)}>Save</Button>",
        None,
        (true, true),
    ),
    c(
        "Link",
        "<Link onClick={set(local.n, 2)}>Terms</Link>",
        None,
        (true, true),
    ),
    c(
        "Checkbox",
        "<Checkbox bind={local.on} label=\"Remember me\" />",
        None,
        (true, false),
    ),
    c(
        "Switch",
        "<Switch bind={local.on} label=\"Alerts\" />",
        None,
        (false, false),
    ),
    c(
        "SegmentedControl",
        "<SegmentedControl bind={local.seg} options={[\"x\", \"y\"]} />",
        Some(1),
        (true, false),
    ),
    c(
        "RadioGroup",
        "<RadioGroup bind={local.plan} options={[\"m\", \"y\"]} />",
        Some(1),
        (true, false),
    ),
    c(
        "Tabs",
        "<Tabs><Tab label=\"One\"><Text>1</Text></Tab><Tab label=\"Two\"><Text>2</Text></Tab></Tabs>",
        Some(1),
        (true, false),
    ),
    c(
        "Accordion",
        "<Accordion><Section title=\"More\"><Text>m</Text></Section></Accordion>",
        Some(0),
        (false, false),
    ),
    c(
        "Menu",
        "<Menu label=\"Actions\"><MenuItem label=\"Rename\" /></Menu>",
        None,
        (true, false),
    ),
    c(
        "Popover",
        "<Popover label=\"Info\"><Text>p</Text></Popover>",
        None,
        (true, false),
    ),
];

/// Where the pointer goes on the control: its middle, or the middle of its part.
fn target(s: &mut Shown, tag: &str, part: Option<u8>) -> Point<Pixels> {
    let b = match (tag, part) {
        (_, None) => s.bounds(tag, 0),
        ("Accordion", Some(i)) => s
            .snap_part(
                tag,
                0,
                ui::ElementId::NamedInteger("trigger".into(), i.into()),
            )
            .bounds(),
        (_, Some(i)) => s.snap_part(tag, 0, usize::from(i)).bounds(),
    };
    middle(b)
}

/// The looks of a control: at rest, under the pointer, pressed with the pointer still on it,
/// and under the pointer again once let go there (the press may have focused or changed it).
fn looks(src: &str, tag: &str, part: Option<u8>) -> [u64; 4] {
    let mut s = Shown::of(src);
    let at = target(&mut s, tag, part);
    let away = point(px(WIDTH - 4.), px(HEIGHT - 4.));
    s.move_to(away, None);
    let rest = picture(&mut s);
    s.move_to(at, None);
    let hover = picture(&mut s);
    s.down(at);
    let pressed = picture(&mut s);
    s.up(at);
    let released = picture(&mut s);
    [rest, hover, pressed, released]
}

fn controls_have_the_hover_and_pressed_looks_of_the_library() {
    let mut missing = Vec::new();
    for c in CONTROLS {
        let [rest, hover, pressed, released] = looks(&view(c.body), c.tag, c.part);
        if c.hover && hover == rest {
            missing.push(format!("{}: no hover look", c.tag));
        }
        // Not only a focus ring or a changed value: the press itself is drawn.
        if c.pressed && (pressed == hover || pressed == released) {
            missing.push(format!("{}: no pressed look", c.tag));
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}

fn a_disabled_control_has_no_hover_look() {
    for (tag, body) in [
        ("Button", "<Button disabled>Locked</Button>"),
        (
            "Checkbox",
            "<Checkbox bind={local.on} label=\"Locked\" disabled />",
        ),
        (
            "Switch",
            "<Switch bind={local.on} label=\"Locked\" disabled />",
        ),
    ] {
        let [rest, hover, pressed, _] = looks(&view(body), tag, None);
        assert_eq!(rest, hover, "{tag}: a hover look while disabled");
        assert_eq!(hover, pressed, "{tag}: a pressed look while disabled");
    }
}

/// A link in a sentence: lighter under the pointer, lighter still pressed, the hover look once
/// let go, and back to rest once the pointer leaves it.
fn a_sentence_link_is_drawn_lighter_on_hover_and_press() {
    let mut s = Shown::of(view(
        "<Text>See <Link onClick={set(local.n, 3)}>the terms</Link> now.</Text>",
    ));
    let link = s.node("Link", 0);
    let b = s.bounds("Text", 0);
    let line = |x: f32| point(b.origin.x + px(x), b.origin.y + px(8.));
    s.move_to(line(1.), None);
    let rest = picture(&mut s);
    let at = (0..60)
        .map(|i| line(4. + i as f32 * 4.))
        .find(|p| {
            s.move_to(*p, None);
            s.read(|pane, _| pane.link_look(link)) == LinkLook::Hover
        })
        .expect("the pointer reaches the link");
    let hover = picture(&mut s);
    s.down(at);
    assert_eq!(s.read(|pane, _| pane.link_look(link)), LinkLook::Pressed);
    let pressed = picture(&mut s);
    assert_ne!(rest, hover, "a hover look");
    assert_ne!(hover, pressed, "a pressed look");
    assert_ne!(rest, pressed, "pressed is not the rest look");
    // Let go on the link (a drag off it would select the words it crossed), then leave it.
    s.up(at);
    assert_eq!(picture(&mut s), hover, "the hover look again once let go");
    s.move_to(line(1.), None);
    assert_eq!(picture(&mut s), rest, "back to rest");
}

fn main() {
    runner::run(
        "control_looks",
        &[
            (
                "controls_have_the_hover_and_pressed_looks_of_the_library",
                controls_have_the_hover_and_pressed_looks_of_the_library,
            ),
            (
                "a_disabled_control_has_no_hover_look",
                a_disabled_control_has_no_hover_look,
            ),
            (
                "a_sentence_link_is_drawn_lighter_on_hover_and_press",
                a_sentence_link_is_drawn_lighter_on_hover_and_press,
            ),
        ],
    );
}
