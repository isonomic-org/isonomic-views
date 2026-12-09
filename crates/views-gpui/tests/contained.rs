// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A contained pane draws every popup inside its own bounds: a pane smaller than the window and
//! placed away from its corner opens popovers, menus, tooltips, select lists, dialogs,
//! questions and notifications near its edges, and not one pixel outside the pane changes.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

mod runner;

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Context, Entity, HeadlessAppContext, IntoElement,
    ParentElement, Render, Styled, Window, WindowBounds, WindowOptions, assets::AllAssets, div, px,
    size, test::TestWindowExt,
};
use views_gpui::{FixtureHost, Host, Limits, MemoryStore, Value, ViewPane};
use views_runtime::Frame;

/// The window, and where the pane sits in it.
const WIN: (f32, f32) = (720., 600.);
const PANE: (f32, f32, f32, f32) = (180., 140., 340., 300.);

const SRC: &str = r#"<View version="0.1" local={{ p: false, d: false, pick: "a", many: [], one: null }}>
  <Col gap="2">
    <Row justify="between">
      <Menu label="Actions">
        <MenuItem label="First action of the menu" />
        <MenuItem label="Second action of the menu" />
        <MenuItem label="Third action of the menu" />
      </Menu>
      <Tooltip text="A tooltip whose words run on for a good while past the edge"><Button>Info</Button></Tooltip>
    </Row>
    <Select bind={local.pick} options={["a", "b", "c", "d", "e", "f", "g", "h"]} />
    <Row justify="end">
      <Popover label="Details" bind={local.p}>
        <Text>A popover body with a few words in it.</Text>
        <Button>Done</Button>
      </Popover>
    </Row>
    <Row gap="2">
      <Button onClick={confirm("Delete the draft?")}>Ask</Button>
      <Button onClick={notify("Saved the draft to the shared folder")}>Tell</Button>
    </Row>
    <Select multiple bind={local.many} options={["one", "two", "three", "four"]} />
    <Combobox bind={local.one} options={["north", "south", "east", "west"]} />
    <Dialog bind={local.d} title="A dialog"><Text>Its body.</Text></Dialog>
  </Col>
</View>"#;

/// An app window with the pane in a box away from the window's corner.
struct App {
    pane: Entity<ViewPane>,
}

impl Render for App {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().pl(px(PANE.0)).pt(px(PANE.1)).child(
            div()
                .w(px(PANE.2))
                .h(px(PANE.3))
                .flex_none()
                .child(self.pane.clone()),
        )
    }
}

/// A host that grants what the view asks and requires popups to stay in the pane.
struct Requires(FixtureHost);

impl Host for Requires {
    fn notify(&self, text: &str) -> Result<(), views_gpui::HostError> {
        self.0.notify(text)
    }
    fn confirm(&self, text: &str) -> Result<(), views_gpui::HostError> {
        self.0.confirm(text)
    }
    fn dialog(&self, title: &str) -> Result<(), views_gpui::HostError> {
        self.0.dialog(title)
    }
    fn contain_overlays(&self) -> bool {
        true
    }
}

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    /// The view in a pane that is contained by the host's requirement (`required`) or by the
    /// app's own setting, or not at all.
    fn new(required: bool, contained: bool) -> Shown {
        Shown::with(SRC, required, contained)
    }

    fn with(src: &'static str, required: bool, contained: bool) -> Shown {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let host: Rc<dyn Host> = if required {
            Rc::new(Requires(FixtureHost::default()))
        } else {
            Rc::new(FixtureHost::default())
        };
        let (h, app) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(WIN.0), px(WIN.1)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| {
                        let pane = cx.new(|cx| {
                            let mut p = ViewPane::with_host(
                                src,
                                host,
                                MemoryStore::handle(),
                                Limits::default(),
                            );
                            if contained {
                                p.set_contained(true, cx);
                            }
                            p
                        });
                        cx.new(|_| App { pane })
                    },
                )
            })
            .expect("window");
        let pane = cx.update(|cx| app.read(cx).pane.clone());
        let mut s = Shown { cx, h, pane };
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

    fn pixels(&mut self) -> (Vec<[u8; 4]>, usize, f32) {
        self.frames();
        let img = self.cx.capture_screenshot(self.h).expect("capture");
        let width = img.width() as usize;
        let scale = img.width() as f32 / WIN.0;
        (img.pixels().map(|p| p.0).collect(), width, scale)
    }

    /// The element ID of the first node with this tag.
    fn eid(&mut self, tag: &str) -> ui::ElementId {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let p = pane.read(cx);
            p.opener_id(p.find(tag).expect("node"), &Frame::root())
        })
    }

    fn click(&mut self, tag: &str) {
        let id = self.eid(tag);
        self.cx
            .update_window(self.h, |_, window, cx| window.click(id, cx))
            .expect("click");
        self.frames();
    }

    fn hover(&mut self, tag: &str) {
        let id = self.eid(tag);
        self.cx
            .update_window(self.h, |_, window, cx| window.hover(id, cx))
            .expect("hover");
        self.frames();
    }

    fn set(&mut self, path: &str, v: Value) {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.update(cx, |p, cx| p.set_state(path, v, cx)))
            .expect("state");
        self.frames();
    }

    fn with_pane<R>(&mut self, f: impl FnOnce(&ViewPane) -> R) -> R {
        let pane = self.pane.clone();
        self.cx.update(|cx| f(pane.read(cx)))
    }
}

/// How many pixels outside the pane, and inside it, differ between two pictures.
fn changed(a: &(Vec<[u8; 4]>, usize, f32), b: &(Vec<[u8; 4]>, usize, f32)) -> (usize, usize) {
    let (pa, width, scale) = a;
    let (x0, y0) = (PANE.0 * scale, PANE.1 * scale);
    let (x1, y1) = ((PANE.0 + PANE.2) * scale, (PANE.1 + PANE.3) * scale);
    let (mut outside, mut inside) = (0, 0);
    for (i, (p, q)) in pa.iter().zip(&b.0).enumerate() {
        if p == q {
            continue;
        }
        let (x, y) = ((i % width) as f32 + 0.5, (i / width) as f32 + 0.5);
        if x >= x0 && x < x1 && y >= y0 && y < y1 {
            inside += 1;
        } else {
            outside += 1;
        }
    }
    (outside, inside)
}

/// Open something with `open` and check it drew inside the pane and nowhere else.
fn stays_inside(what: &str, open: impl FnOnce(&mut Shown)) {
    stays_inside_of(SRC, what, open)
}

fn stays_inside_of(src: &'static str, what: &str, open: impl FnOnce(&mut Shown)) {
    let mut s = Shown::with(src, true, false);
    let before = s.pixels();
    open(&mut s);
    let after = s.pixels();
    let (outside, inside) = changed(&before, &after);
    assert!(inside > 0, "the {what} was drawn");
    assert_eq!(
        outside, 0,
        "the {what} drew {outside} pixels outside the pane"
    );
}

fn a_menu_opens_inside_the_pane() {
    stays_inside("menu", |s| {
        s.click("Menu");
        let open = s.with_pane(|p| p.contained());
        assert!(open);
    });
}

fn a_popover_at_the_pane_edge_opens_inside_it() {
    stays_inside("popover", |s| s.set("local.p", Value::Bool(true)));
}

fn a_popover_opened_by_its_button_stays_inside() {
    stays_inside("popover", |s| s.click("Popover"));
}

fn a_tooltip_at_the_pane_edge_shows_inside_it() {
    stays_inside("tooltip", |s| s.hover("Button"));
}

fn a_select_list_opens_inside_the_pane() {
    stays_inside("select list", |s| s.click("Select"));
}

fn a_list_of_several_choices_and_a_combobox_open_inside() {
    let mut s = Shown::new(true, false);
    let before = s.pixels();
    let id = s.with_pane(|p| {
        let doc = p.runtime().doc();
        let many = doc
            .preorder()
            .into_iter()
            .filter(|id| doc.nodes[id].tag == "Select")
            .nth(1)
            .expect("multiple");
        p.opener_id(many, &Frame::root())
    });
    s.cx.update_window(s.h, |_, window, cx| window.click(id, cx))
        .expect("click");
    let after = s.pixels();
    let (outside, inside) = changed(&before, &after);
    assert!(
        inside > 0 && outside == 0,
        "{outside} outside, {inside} inside"
    );
    stays_inside("combobox list", |s| s.click("Combobox"));
}

fn a_dialog_covers_only_the_pane() {
    stays_inside("dialog", |s| s.set("local.d", Value::Bool(true)));
}

fn a_question_and_a_notification_stay_inside() {
    stays_inside("question", |s| {
        let ask = s.with_pane(|p| {
            let doc = p.runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == "Button")
                .nth(2)
        });
        let id = s.with_pane(|p| p.opener_id(ask.expect("Ask"), &Frame::root()));
        s.cx.update_window(s.h, |_, window, cx| window.click(id, cx))
            .expect("click");
    });
    stays_inside("notification", |s| {
        let tell = s.with_pane(|p| {
            let doc = p.runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == "Button")
                .nth(3)
        });
        let id = s.with_pane(|p| p.opener_id(tell.expect("Tell"), &Frame::root()));
        s.cx.update_window(s.h, |_, window, cx| window.click(id, cx))
            .expect("click");
        s.frames();
        assert_eq!(s.with_pane(|p| p.contained_notes_shown()), 1);
    });
}

fn the_app_can_contain_a_pane_the_host_does_not() {
    let mut s = Shown::new(false, true);
    assert!(s.with_pane(|p| p.contained()));
    let before = s.pixels();
    s.set("local.p", Value::Bool(true));
    let after = s.pixels();
    let (outside, inside) = changed(&before, &after);
    assert!(
        inside > 0 && outside == 0,
        "{outside} outside, {inside} inside"
    );
}

fn the_app_cannot_turn_off_what_the_host_requires() {
    let mut s = Shown::new(true, false);
    let pane = s.pane.clone();
    s.cx.update(|cx| pane.update(cx, |p, cx| p.set_contained(false, cx)));
    assert!(s.with_pane(|p| p.contained()));
}

/// Without containment the same popover reaches past the pane: the check above can fail.
fn an_uncontained_popover_reaches_past_the_pane() {
    let mut s = Shown::new(false, false);
    assert!(!s.with_pane(|p| p.contained()));
    let before = s.pixels();
    s.set("local.p", Value::Bool(true));
    let after = s.pixels();
    let (outside, _) = changed(&before, &after);
    assert!(
        outside > 0,
        "the library's popover is drawn over the window"
    );
}

const FIELDS: &str = r#"<View version="0.1" local={{ name: "", d: null, dt: null, t: "" }}>
  <Col gap="2">
    <TextField bind={local.name} />
    <DatePicker bind={local.d} />
    <DatePicker bind={local.dt} time />
    <TimePicker bind={local.t} />
  </Col>
</View>"#;

/// The element ID of the `nth` node with this tag.
fn nth_id(s: &mut Shown, tag: &str, nth: usize) -> ui::ElementId {
    s.with_pane(|p| {
        let doc = p.runtime().doc();
        let id = doc
            .preorder()
            .into_iter()
            .filter(|id| doc.nodes[id].tag == tag)
            .nth(nth)
            .expect("node");
        p.opener_id(id, &Frame::root())
    })
}

fn click_nth(s: &mut Shown, tag: &str, nth: usize) {
    let id = nth_id(s, tag, nth);
    s.cx.update_window(s.h, |_, window, cx| window.click(id, cx))
        .expect("click");
}

fn a_date_picker_calendar_opens_inside_the_pane() {
    stays_inside_of(FIELDS, "calendar", |s| click_nth(s, "DatePicker", 0));
    stays_inside_of(FIELDS, "calendar with a time", |s| {
        click_nth(s, "DatePicker", 1)
    });
}

fn a_time_picker_opens_nothing_and_takes_keys() {
    stays_inside_of(FIELDS, "time field", |s| {
        click_nth(s, "TimePicker", 0);
        s.cx.update_window(s.h, |_, window, cx| window.press("up", cx))
            .expect("keys");
        s.frames();
        let t = s.with_pane(|p| p.runtime().get(&["local".into(), "t".into()]));
        assert!(
            t.as_str().is_some_and(|t| t.len() == 5),
            "the typed field set a time: {t:?}"
        );
    });
}

/// A right click on the text field, through the date picker button just under it.
fn right_click_the_text_field(s: &mut Shown) {
    let id = nth_id(s, "DatePicker", 0);
    s.cx.update_window(s.h, |_, window, cx| {
        let options = ui::test::ClickOptions::new()
            .with_button(ui::MouseButton::Right)
            .with_offset(ui::point(px(280.), px(-26.)));
        window.click_with_options(id, options, cx)
    })
    .expect("right click");
}

fn a_text_field_right_click_opens_no_menu_outside() {
    stays_inside_of(FIELDS, "text field", right_click_the_text_field);
}

/// Without containment the right click does open the field's menu, and it reaches past the
/// pane: the check above can fail.
fn an_uncontained_text_field_menu_reaches_past_the_pane() {
    let mut s = Shown::with(FIELDS, false, false);
    let before = s.pixels();
    right_click_the_text_field(&mut s);
    let after = s.pixels();
    let (outside, _) = changed(&before, &after);
    assert!(outside > 0, "the field's menu is drawn over the window");
}

fn main() {
    runner::run(
        "contained",
        &[
            ("a_menu_opens_inside_the_pane", a_menu_opens_inside_the_pane),
            (
                "a_popover_at_the_pane_edge_opens_inside_it",
                a_popover_at_the_pane_edge_opens_inside_it,
            ),
            (
                "a_popover_opened_by_its_button_stays_inside",
                a_popover_opened_by_its_button_stays_inside,
            ),
            (
                "a_tooltip_at_the_pane_edge_shows_inside_it",
                a_tooltip_at_the_pane_edge_shows_inside_it,
            ),
            (
                "a_select_list_opens_inside_the_pane",
                a_select_list_opens_inside_the_pane,
            ),
            (
                "a_list_of_several_choices_and_a_combobox_open_inside",
                a_list_of_several_choices_and_a_combobox_open_inside,
            ),
            (
                "a_dialog_covers_only_the_pane",
                a_dialog_covers_only_the_pane,
            ),
            (
                "a_question_and_a_notification_stay_inside",
                a_question_and_a_notification_stay_inside,
            ),
            (
                "the_app_can_contain_a_pane_the_host_does_not",
                the_app_can_contain_a_pane_the_host_does_not,
            ),
            (
                "the_app_cannot_turn_off_what_the_host_requires",
                the_app_cannot_turn_off_what_the_host_requires,
            ),
            (
                "a_date_picker_calendar_opens_inside_the_pane",
                a_date_picker_calendar_opens_inside_the_pane,
            ),
            (
                "a_time_picker_opens_nothing_and_takes_keys",
                a_time_picker_opens_nothing_and_takes_keys,
            ),
            (
                "a_text_field_right_click_opens_no_menu_outside",
                a_text_field_right_click_opens_no_menu_outside,
            ),
            (
                "an_uncontained_text_field_menu_reaches_past_the_pane",
                an_uncontained_text_field_menu_reaches_past_the_pane,
            ),
            (
                "an_uncontained_popover_reaches_past_the_pane",
                an_uncontained_popover_reaches_past_the_pane,
            ),
        ],
    );
}
