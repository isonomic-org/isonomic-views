// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The names an icon and a slot are read by, and the warning for an icon name from an
//! expression that is not in the icon set. Like `live.rs`, this file has its own `main`: the
//! UI platform must be created on the main thread.

mod icon_support;

use std::rc::Rc;

use icon_support::Shown;
use ui::Role;
use views_runtime::{DenyAll, FixtureHost};

/// The accessible names of the elements of `role` the last frame drew, sorted.
fn named(s: &mut Shown, role: Role) -> Vec<String> {
    let mut out: Vec<String> =
        s.cx.update_window(s.h, |_, window, _| {
            ui::base::test_support::snapshots(window)
                .into_iter()
                .filter(|e| e.role() == Some(role))
                .filter_map(|e| e.label().map(str::to_string))
                .collect()
        })
        .expect("window");
    out.sort();
    out
}

/// Given `<Icon name="star" label="Favourite" />`, one labelled from `local.l` and one with no
/// label, when the view is drawn, then the labelled icons are images named by their labels
/// (also as alternative text), and the unlabelled one is not in the tree.
fn an_icon_label_is_the_name_it_is_read_by() {
    let src = r#"<View version="0.1" local={{ l: "Due soon" }}>
  <Icon name="star" label="Favourite" />
  <Icon name="calendar" label={local.l} />
  <Icon name="bell" />
</View>"#;
    let mut s = Shown::new(src, Rc::new(DenyAll));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    assert_eq!(s.alternatives(), ["Favourite", "Due soon"]);
    assert_eq!(named(&mut s, Role::Image), ["Due soon", "Favourite"]);
}

/// Given a decorative icon beside "Saved", a labelled warning icon beside "Low battery" and
/// an icon whose label is only spaces, when drawn, then exactly one image is named: the
/// warning.
fn a_decorative_icon_is_not_read_and_a_labelled_one_is() {
    let src = r#"<View version="0.1">
  <Row class="gap-2"><Icon name="check" /><Text>Saved</Text></Row>
  <Row class="gap-2"><Icon name="triangle-alert" tone="warning" label=" Warning " /><Text>Low battery</Text></Row>
  <Icon name="star" label="  " />
</View>"#;
    let mut s = Shown::new(src, Rc::new(DenyAll));
    assert_eq!(s.alternatives(), ["Warning"]);
    assert_eq!(named(&mut s, Role::Image), ["Warning"]);
}

/// Given labelled icons of each size, when drawn, then each named image is exactly the
/// icon's size: the name adds nothing to the layout.
fn a_label_does_not_change_the_icon_size() {
    let src = r#"<View version="0.1"><Row>
  <Icon name="star" size="sm" label="sm" /><Icon name="star" label="md" /><Icon name="star" size="lg" label="lg" />
</Row></View>"#;
    let mut s = Shown::new(src, Rc::new(DenyAll));
    let mut sizes: Vec<(String, (i32, i32))> =
        s.cx.update_window(s.h, |_, window, _| {
            ui::base::test_support::snapshots(window)
                .into_iter()
                .filter(|e| e.role() == Some(Role::Image))
                .map(|e| {
                    let b = e.bounds();
                    let whole = |p: ui::Pixels| f32::from(p).round() as i32;
                    (
                        e.label().unwrap_or_default().to_string(),
                        (whole(b.size.width), whole(b.size.height)),
                    )
                })
                .collect()
        })
        .expect("window");
    sizes.sort();
    assert_eq!(
        sizes,
        [
            ("lg".to_string(), (28, 28)),
            ("md".to_string(), (16, 16)),
            ("sm".to_string(), (14, 14)),
        ]
    );
}

/// Given `<Icon name={local.i} />` with `local.i` = `"trash-2"` and one with a null name,
/// when drawn, then exactly one `bad-value` is on the first icon and its hint offers
/// `trash-can`; a literal is left to the validator.
fn an_icon_name_from_an_expression_outside_the_catalog_is_reported() {
    let src = r#"<View version="0.1" local={{ i: "trash-2", none: null }}>
  <Icon name={local.i} />
  <Icon name={local.none} />
</View>"#;
    let mut s = Shown::new(src, Rc::new(DenyAll));
    let icon = s.nodes("Icon")[0];
    let d = s.diagnostics();
    let bad: Vec<_> = d.iter().filter(|d| d.code == "bad-value").collect();
    assert_eq!(bad.len(), 1, "{d:?}");
    assert_eq!(bad[0].node, Some(icon));
    assert!(bad[0].message.contains("'trash-2'"), "{}", bad[0].message);
    let hint = bad[0].hint.as_deref().unwrap_or_default();
    assert!(hint.contains("trash-can"), "{hint}");
}

/// Given an icon whose name flips from `star` to `no-such-icon` and back at a button press,
/// when the button is pressed twice, then the warning appears and then goes.
fn the_fallback_warning_follows_the_name() {
    let src = r#"<View version="0.1" local={{ i: "star" }}>
  <Icon name={local.i} />
  <Button onClick={set(local.i, local.i == "star" ? "no-such-icon" : "star")}>Flip</Button>
</View>"#;
    let mut s = Shown::new(src, Rc::new(DenyAll));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let pane = s.pane.clone();
    let button = s.nodes("Button")[0];
    let flip = |s: &mut Shown| {
        let id = s.cx.update(|cx| {
            pane.read(cx)
                .opener_id(button, &views_runtime::Frame::root())
        });
        s.cx.update_window(s.h, |_, window, cx| {
            ui::test::TestWindowExt::click(window, id, cx)
        })
        .expect("click");
        s.frames();
    };
    flip(&mut s);
    assert_eq!(s.codes(), ["bad-value"]);
    flip(&mut s);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given icons in a `For` over a wrong name and a right one, when the list loses the wrong
/// one, then the warning goes with it.
fn a_loop_instance_takes_its_warning_with_it() {
    let src = r#"<View version="0.1" local={{ names: ["nope", "star"] }}>
  <For each={local.names} as="n"><Icon name={n} label={n} /></For>
  <Button onClick={set(local.names, ["star"])}>Drop</Button>
</View>"#;
    let mut s = Shown::new(src, Rc::new(DenyAll));
    assert_eq!(s.codes(), ["bad-value"]);
    assert_eq!(named(&mut s, Role::Image), ["nope", "star"]);
    let pane = s.pane.clone();
    let button = s.nodes("Button")[0];
    let id = s.cx.update(|cx| {
        pane.read(cx)
            .opener_id(button, &views_runtime::Frame::root())
    });
    s.cx.update_window(s.h, |_, window, cx| {
        ui::test::TestWindowExt::click(window, id, cx)
    })
    .expect("click");
    s.frames();
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given `<Slot name="intro-video" label="Introduction">` on a host that denies it, when the
/// pane draws, then the notice in its place names it, `shown` gives the notice, and the
/// slot is a group named by the label.
fn a_denied_slot_names_what_it_was_for() {
    let src = r#"<View version="0.1"><Slot name="intro-video" label="Introduction" height="md" /></View>"#;
    let mut s = Shown::new(src, Rc::new(DenyAll));
    let slot = s.nodes("Slot")[0];
    let notice = "Introduction is not available here.";
    assert_eq!(s.shown(slot).as_deref(), Some(notice));
    assert_eq!(named(&mut s, Role::Group), ["Introduction"]);
}

/// Given a denied slot with no label and one whose label is only spaces, when the pane
/// draws, then each shows the fixed sentence and neither is a named group.
fn a_denied_slot_without_label_shows_the_fixed_notice() {
    let src = r#"<View version="0.1"><Slot name="a" /><Slot name="b" label="  " /></View>"#;
    let mut s = Shown::new(src, Rc::new(DenyAll));
    let fixed = "This content is not available here.";
    for slot in s.nodes("Slot") {
        assert_eq!(s.shown(slot).as_deref(), Some(fixed));
    }
    assert!(named(&mut s, Role::Group).is_empty());
}

/// Given a granted slot labelled from an expression, when the pane draws and the label
/// changes, then the slot is a group named by the label, which follows the expression.
fn a_granted_slot_is_a_group_named_by_its_label() {
    let src = r#"<View version="0.1" local={{ l: "Meeting notes" }}>
  <Slot name="notes" label={local.l} />
  <Button onClick={set(local.l, "Minutes")}>Rename</Button>
</View>"#;
    let host = Rc::new(FixtureHost::default().with_slot("notes"));
    let mut s = Shown::new(src, host);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    assert_eq!(named(&mut s, Role::Group), ["Meeting notes"]);
    let pane = s.pane.clone();
    let button = s.nodes("Button")[0];
    let id = s.cx.update(|cx| {
        pane.read(cx)
            .opener_id(button, &views_runtime::Frame::root())
    });
    s.cx.update_window(s.h, |_, window, cx| {
        ui::test::TestWindowExt::click(window, id, cx)
    })
    .expect("click");
    s.frames();
    assert_eq!(named(&mut s, Role::Group), ["Minutes"]);
}

/// The accessible name and the size in whole pixels of each element of `role`, sorted.
fn sized(s: &mut Shown, role: Role) -> Vec<(String, (i32, i32))> {
    let mut out: Vec<(String, (i32, i32))> =
        s.cx.update_window(s.h, |_, window, _| {
            ui::base::test_support::snapshots(window)
                .into_iter()
                .filter(|e| e.role() == Some(role))
                .map(|e| {
                    let b = e.bounds();
                    let whole = |p: ui::Pixels| f32::from(p).round() as i32;
                    (
                        e.label().unwrap_or_default().to_string(),
                        (whole(b.size.width), whole(b.size.height)),
                    )
                })
                .collect()
        })
        .expect("window");
    out.sort();
    out
}

/// Press the `nth` button of the view and draw.
fn press(s: &mut Shown, nth: usize) {
    let pane = s.pane.clone();
    let button = s.nodes("Button")[nth];
    let id = s.cx.update(|cx| {
        pane.read(cx)
            .opener_id(button, &views_runtime::Frame::root())
    });
    s.cx.update_window(s.h, |_, window, cx| {
        ui::test::TestWindowExt::click(window, id, cx)
    })
    .expect("click");
    s.frames();
}

/// Given only icons without a label, when drawn, then no element is an image at all.
fn unlabelled_icons_are_not_images() {
    let src = r#"<View version="0.1"><Row><Icon name="check" /><Icon name="star" size="lg" tone="info" /></Row></View>"#;
    let mut s = Shown::new(src, Rc::new(DenyAll));
    assert!(sized(&mut s, Role::Image).is_empty());
    assert!(s.alternatives().is_empty());
}

/// Given an icon with a wrong name from an expression under an `If`, when the `If` turns
/// false, then the icon's warning goes with it.
fn a_hidden_icon_takes_its_warning_with_it() {
    let src = r#"<View version="0.1" local={{ on: true, i: "nope" }}>
  <If when={local.on}><Icon name={local.i} /></If>
  <Button onClick={set(local.on, false)}>Hide</Button>
</View>"#;
    let mut s = Shown::new(src, Rc::new(DenyAll));
    assert_eq!(s.codes(), ["bad-value"]);
    press(&mut s, 0);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given labelled slots with layout classes, one spanning both columns of a grid and one
/// `w-64` in a row, when drawn, then the named group is the slot itself and the classes
/// place it: the first is as wide as the two columns, the second 256 pixels wide.
fn a_labelled_slot_keeps_its_layout_classes() {
    let src = r#"<View version="0.1">
  <Grid cols={2} class="gap-2"><Slot name="wide" label="Wide" class="col-span-2" /><Slot name="a" label="One" /><Slot name="b" label="Two" /></Grid>
  <Row><Slot name="fixed" label="Fixed" class="w-64" /><Text>after</Text></Row>
</View>"#;
    let mut s = Shown::new(src, Rc::new(DenyAll));
    let got = sized(&mut s, Role::Group);
    let width = |n: &str| got.iter().find(|g| g.0 == n).map(|g| g.1.0).expect(n);
    assert_eq!(width("Fixed"), 256, "{got:?}");
    assert_eq!(width("One"), width("Two"), "{got:?}");
    assert_eq!(width("Wide"), 2 * width("One") + 8, "{got:?}");
}

/// Given a slot label with runs of spaces and a line break, when the slot is denied, then
/// the notice and the group's name read it with single spaces.
fn a_slot_label_reads_with_single_spaces() {
    let src = "<View version=\"0.1\"><Slot name=\"x\" label=\"  Private \n  draft \" /></View>";
    let mut s = Shown::new(src, Rc::new(DenyAll));
    let slot = s.nodes("Slot")[0];
    assert_eq!(
        s.shown(slot).as_deref(),
        Some("Private draft is not available here.")
    );
    assert_eq!(named(&mut s, Role::Group), ["Private draft"]);
}

fn main() {
    icon_support::run(
        "media_labels",
        &[
            (
                "an_icon_label_is_the_name_it_is_read_by",
                an_icon_label_is_the_name_it_is_read_by,
            ),
            (
                "a_decorative_icon_is_not_read_and_a_labelled_one_is",
                a_decorative_icon_is_not_read_and_a_labelled_one_is,
            ),
            (
                "a_label_does_not_change_the_icon_size",
                a_label_does_not_change_the_icon_size,
            ),
            (
                "an_icon_name_from_an_expression_outside_the_catalog_is_reported",
                an_icon_name_from_an_expression_outside_the_catalog_is_reported,
            ),
            (
                "the_fallback_warning_follows_the_name",
                the_fallback_warning_follows_the_name,
            ),
            (
                "a_loop_instance_takes_its_warning_with_it",
                a_loop_instance_takes_its_warning_with_it,
            ),
            (
                "a_denied_slot_names_what_it_was_for",
                a_denied_slot_names_what_it_was_for,
            ),
            (
                "a_denied_slot_without_label_shows_the_fixed_notice",
                a_denied_slot_without_label_shows_the_fixed_notice,
            ),
            (
                "a_granted_slot_is_a_group_named_by_its_label",
                a_granted_slot_is_a_group_named_by_its_label,
            ),
            (
                "unlabelled_icons_are_not_images",
                unlabelled_icons_are_not_images,
            ),
            (
                "a_hidden_icon_takes_its_warning_with_it",
                a_hidden_icon_takes_its_warning_with_it,
            ),
            (
                "a_labelled_slot_keeps_its_layout_classes",
                a_labelled_slot_keeps_its_layout_classes,
            ),
            (
                "a_slot_label_reads_with_single_spaces",
                a_slot_label_reads_with_single_spaces,
            ),
        ],
    );
}
