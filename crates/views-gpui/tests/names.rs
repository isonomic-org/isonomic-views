// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Each form control's `label` is the accessible name of the control itself: the node that
//! carries the control's role, not a group around it. A segmented control and a color picker
//! are sets of buttons, so their name is on the group that holds them. Popups the host
//! contains, as a pane does by default, draw a select, a combobox and a date picker as an
//! opener button; that button carries the name, and so does the library's own control when
//! popups may reach over the window.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod contained_support;
mod layout_support;
mod qa_support;

use qa_support::Case;
use ui::{AnyWindowHandle, HeadlessAppContext, Role, test::TestQueryExt};

/// One control of kind `tag`, labelled `Name of <tag>`, with the extra attributes `attrs`.
fn view(tag: &str, attrs: &str) -> String {
    format!(
        r#"<View version="0.1" local={{{{ t: "", n: 1, on: false, s: "a", many: [], d: "2026-03-04", h: "09:30", m: "2026-03", tags: [], c: "blue", code: "", r: 2 }}}}>
  <Col class="gap-2">
    <{tag} {attrs} label="Name of {tag}" />
  </Col>
</View>"#
    )
}

/// The roles of the elements the last frame drew with the accessible name `name`.
fn roles(cx: &mut HeadlessAppContext, h: AnyWindowHandle, name: &str) -> Vec<Option<Role>> {
    cx.update_window(h, |_, window, _| {
        window
            .find_all_by_label(name)
            .iter()
            .map(|e| e.role())
            .collect()
    })
    .expect("window")
}

/// The control `tag` drawn with `attrs` carries its label as its name, on a node of `role`.
fn named(tag: &str, attrs: &str, role: Role) {
    named_in(tag, attrs, role, true);
}

/// As `named`, in a pane that lets its popups reach over the window: the controls with a
/// popup are then the library's own, not an opener button.
fn named_free(tag: &str, attrs: &str, role: Role) {
    named_in(tag, attrs, role, false);
}

fn named_in(tag: &str, attrs: &str, role: Role, contained: bool) {
    // The fixture host leaves containment to the pane; a pane with no host must contain.
    let mut s = if contained {
        qa_support::open(&view(tag, attrs), 720., 900.)
    } else {
        qa_support::with_fixtures(&view(tag, attrs), 720., 900.)
    };
    if !contained {
        let pane = s.pane.clone();
        s.cx.update(|cx| pane.update(cx, |p, cx| p.set_contained(false, cx)));
        s.frames();
    }
    let name = format!("Name of {tag}");
    let found = roles(&mut s.cx, s.h, &name);
    assert!(
        found.contains(&Some(role)),
        "{tag} {attrs} (contained {contained}): no {role:?} named {name:?}, only {found:?}"
    );
    if role != Role::Group {
        assert!(
            !found.contains(&Some(Role::Group)),
            "{tag} {attrs} (contained {contained}): the name is on a group too: {found:?}"
        );
    }
}

/// The control `tag`, in a pane whose host contains its popups, carries its name on a node
/// that is not a group.
fn named_contained(tag: &str, attrs: &str) {
    let mut s = contained_support::Shown::with(&view(tag, attrs), true, false);
    let name = format!("Name of {tag}");
    let found = roles(&mut s.cx, s.h, &name);
    assert!(
        found.iter().any(|r| r.is_some() && *r != Some(Role::Group)),
        "contained {tag} {attrs}: no control named {name:?}, only {found:?}"
    );
}

fn a_text_field_is_named() {
    named("TextField", "bind={local.t}", Role::TextInput);
}

fn a_text_area_is_named() {
    named("TextArea", "bind={local.t}", Role::MultilineTextInput);
}

fn a_number_input_is_named() {
    named("NumberInput", "bind={local.n}", Role::SpinButton);
}

fn a_select_is_named() {
    named(
        "Select",
        r#"bind={local.s} options={["a", "b"]}"#,
        Role::Button,
    );
    named_free(
        "Select",
        r#"bind={local.s} options={["a", "b"]}"#,
        Role::ComboBox,
    );
}

fn a_multiple_select_is_named() {
    named(
        "Select",
        r#"bind={local.many} multiple options={["a", "b"]}"#,
        Role::Button,
    );
    named_free(
        "Select",
        r#"bind={local.many} multiple options={["a", "b"]}"#,
        Role::ComboBox,
    );
}

fn a_combobox_is_named() {
    named(
        "Combobox",
        r#"bind={local.s} options={["a", "b"]}"#,
        Role::Button,
    );
    named_free(
        "Combobox",
        r#"bind={local.s} options={["a", "b"]}"#,
        Role::ComboBox,
    );
}

fn a_multiple_combobox_is_named() {
    named(
        "Combobox",
        r#"bind={local.many} multiple options={["a", "b"]}"#,
        Role::Button,
    );
    named_free(
        "Combobox",
        r#"bind={local.many} multiple options={["a", "b"]}"#,
        Role::ComboBox,
    );
}

fn a_checkbox_is_named() {
    named("Checkbox", "bind={local.on}", Role::CheckBox);
}

fn a_switch_is_named() {
    named("Switch", "bind={local.on}", Role::Switch);
}

fn a_radio_group_is_named() {
    named(
        "RadioGroup",
        r#"bind={local.s} options={["a", "b"]}"#,
        Role::RadioGroup,
    );
}

fn a_slider_is_named() {
    named("Slider", "bind={local.n}", Role::Slider);
}

fn a_rating_is_named() {
    named("Rating", "bind={local.r}", Role::Slider);
}

fn a_date_picker_is_named() {
    named("DatePicker", "bind={local.d}", Role::Button);
    named_free("DatePicker", "bind={local.d}", Role::ComboBox);
}

fn a_date_range_picker_is_named() {
    named("DatePicker", "bind={local.d} range", Role::Button);
    named_free("DatePicker", "bind={local.d} range", Role::ComboBox);
}

fn a_date_and_time_picker_is_named() {
    named("DatePicker", "bind={local.d} time", Role::Button);
    named_free("DatePicker", "bind={local.d} time", Role::ComboBox);
}

/// Every `type` of text field carries its label as its name, on the input role of its kind.
fn every_kind_of_text_field_is_named() {
    for (kind, role) in [
        ("password", Role::PasswordInput),
        ("email", Role::EmailInput),
        ("url", Role::UrlInput),
        ("tel", Role::PhoneNumberInput),
        ("search", Role::SearchInput),
    ] {
        named(
            "TextField",
            &format!(r#"bind={{local.t}} type="{kind}""#),
            role,
        );
    }
}

/// A field in a form, with a required mark, help and an error, is still named by its label
/// alone.
fn a_field_with_help_and_an_error_is_named() {
    named(
        "NumberInput",
        r#"bind={local.n} required description="Help." error="Wrong.""#,
        Role::SpinButton,
    );
    named(
        "Rating",
        r#"bind={local.r} required description="Help." error="Wrong.""#,
        Role::Slider,
    );
}

fn a_time_picker_is_named() {
    named("TimePicker", "bind={local.h}", Role::TimeInput);
}

fn a_tag_input_is_named() {
    named("TagInput", "bind={local.tags}", Role::TextInput);
}

fn a_code_input_is_named() {
    named("CodeInput", "bind={local.code}", Role::TextInput);
}

fn a_segmented_control_is_named() {
    named(
        "SegmentedControl",
        r#"bind={local.s} options={["a", "b"]}"#,
        Role::Group,
    );
}

fn a_color_picker_is_named() {
    named("ColorPicker", "bind={local.c}", Role::Group);
}

/// The month picker's name adds the month it holds.
fn a_month_picker_is_named() {
    let mut s = qa_support::open(&view("MonthPicker", "bind={local.m}"), 720., 900.);
    let found = roles(&mut s.cx, s.h, "Name of MonthPicker: March 2026");
    assert!(found.contains(&Some(Role::Button)), "only {found:?}");
}

fn contained_controls_are_named() {
    for (tag, attrs) in [
        ("Select", r#"bind={local.s} options={["a", "b"]}"#),
        (
            "Select",
            r#"bind={local.many} multiple options={["a", "b"]}"#,
        ),
        ("Combobox", r#"bind={local.s} options={["a", "b"]}"#),
        ("DatePicker", "bind={local.d}"),
        ("TimePicker", "bind={local.h}"),
        ("TextField", "bind={local.t}"),
        ("TextArea", "bind={local.t}"),
        ("NumberInput", "bind={local.n}"),
        (
            "Combobox",
            r#"bind={local.many} multiple options={["a", "b"]}"#,
        ),
        ("DatePicker", "bind={local.d} range"),
        ("DatePicker", "bind={local.d} time"),
        ("Checkbox", "bind={local.on}"),
        ("Switch", "bind={local.on}"),
        ("RadioGroup", r#"bind={local.s} options={["a", "b"]}"#),
        ("Slider", "bind={local.n}"),
        ("Rating", "bind={local.r}"),
        ("TagInput", "bind={local.tags}"),
        ("CodeInput", "bind={local.code}"),
    ] {
        named_contained(tag, attrs);
    }
}

const CASES: &[Case] = &[
    ("a_text_field_is_named", a_text_field_is_named),
    ("a_text_area_is_named", a_text_area_is_named),
    ("a_number_input_is_named", a_number_input_is_named),
    ("a_select_is_named", a_select_is_named),
    ("a_multiple_select_is_named", a_multiple_select_is_named),
    ("a_combobox_is_named", a_combobox_is_named),
    ("a_multiple_combobox_is_named", a_multiple_combobox_is_named),
    ("a_checkbox_is_named", a_checkbox_is_named),
    ("a_switch_is_named", a_switch_is_named),
    ("a_radio_group_is_named", a_radio_group_is_named),
    ("a_slider_is_named", a_slider_is_named),
    ("a_rating_is_named", a_rating_is_named),
    ("a_date_picker_is_named", a_date_picker_is_named),
    ("a_date_range_picker_is_named", a_date_range_picker_is_named),
    (
        "a_date_and_time_picker_is_named",
        a_date_and_time_picker_is_named,
    ),
    (
        "every_kind_of_text_field_is_named",
        every_kind_of_text_field_is_named,
    ),
    (
        "a_field_with_help_and_an_error_is_named",
        a_field_with_help_and_an_error_is_named,
    ),
    ("a_time_picker_is_named", a_time_picker_is_named),
    ("a_tag_input_is_named", a_tag_input_is_named),
    ("a_code_input_is_named", a_code_input_is_named),
    ("a_segmented_control_is_named", a_segmented_control_is_named),
    ("a_color_picker_is_named", a_color_picker_is_named),
    ("a_month_picker_is_named", a_month_picker_is_named),
    ("contained_controls_are_named", contained_controls_are_named),
];

fn main() {
    qa_support::run("names", CASES, &[]);
}
