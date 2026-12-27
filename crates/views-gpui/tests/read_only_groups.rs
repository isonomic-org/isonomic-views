// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Groups and states of form controls in a hidden window: a `CheckboxGroup` bound to a list,
//! read-only controls that keep their value, a disabled `Field` or `Form` that disables what
//! it holds, a field's help under its label and its optional mark, labels beside the control,
//! and a vertical `Slider`.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::{Bounds, Pixels, Role};

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>{body}</View>")
}

fn of_role(s: &mut Shown, role: Role) -> Vec<ElementSnapshot> {
    let mut all: Vec<ElementSnapshot> = s.window(|window, _| {
        ui::base::test_support::snapshots(window)
            .into_iter()
            .filter(|e| e.role() == Some(role) && e.visible())
            .collect()
    });
    all.sort_by(|a, b| f32::from(a.bounds().top()).total_cmp(&f32::from(b.bounds().top())));
    all.dedup_by(|a, b| a.bounds() == b.bounds());
    all
}

/// Where the part `part` ("field-label", "field-help" or "field-mark") of the first field
/// was drawn.
fn part_at(s: &mut Shown, part: &str) -> Bounds<Pixels> {
    let id = ui::ElementId::Name(part.to_string().into());
    s.window(|window, _| {
        ui::base::test_support::snapshots(window)
            .into_iter()
            .find(|e| e.visible() && e.path().last() == Some(&id))
            .map(|e| e.bounds())
    })
    .unwrap_or_else(|| panic!("no {part} drawn"))
}

/// Given a checkbox group bound to a list, when boxes are pressed, then the list holds the
/// ticked values in the order of the options and onChange runs with it; a bound value that
/// is not a list ticks none, and a press stores a list.
fn a_checkbox_group_keeps_a_list_of_the_ticked_values() {
    let src = view(
        "days: [\"wed\"], n: 0",
        r#"<CheckboxGroup bind={local.days} label="Days" onChange={set(local.n, len(event))} options={[{label: "Mon", value: "mon"}, {label: "Tue", value: "tue"}, {label: "Wed", value: "wed", description: "Half day."}]} />"#,
    );
    let mut s = Shown::of(src);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let boxes = of_role(&mut s, Role::CheckBox);
    assert_eq!(boxes.len(), 3);
    assert_eq!(boxes[2].checked(), Some(true));
    assert_eq!(boxes[0].checked(), Some(false));
    s.press_at(boxes[0].bounds().center());
    assert_eq!(s.local("days"), list(&["mon", "wed"]));
    assert_eq!(s.local("n"), Value::Num(2.0));
    s.press_at(boxes[2].bounds().center());
    assert_eq!(s.local("days"), list(&["mon"]));
    let group = of_role(&mut s, Role::Group);
    assert!(group.iter().any(|g| g.label() == Some("Days")));
    s.set("local.days", Value::Bool(true));
    let boxes = of_role(&mut s, Role::CheckBox);
    assert!(boxes.iter().all(|b| b.checked() == Some(false)));
    s.press_at(boxes[1].bounds().center());
    assert_eq!(s.local("days"), list(&["tue"]));
}

/// Given a required checkbox group in a form with nothing ticked, when the form is
/// submitted, then the submit is stopped and the group says so.
fn a_required_checkbox_group_stops_a_submit() {
    let src = view(
        "days: [], sent: 0",
        r#"<Form onSubmit={set(local.sent, 1)}><CheckboxGroup bind={local.days} label="Days" required options={["Mon", "Tue"]} /><Button type="submit">Go</Button></Form>"#,
    );
    let mut s = Shown::of(src);
    s.press_button(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    assert!(s.error("CheckboxGroup", 0).is_some());
    s.set("local.days", list(&["Mon"]));
    s.press_button(0);
    assert_eq!(s.local("sent"), Value::Num(1.0));
}

/// Given read-only controls, when they are pressed, then their values stay, onChange does
/// not run, and they are not drawn as disabled.
fn read_only_controls_keep_their_values() {
    let src = view(
        "b: true, w: false, s: \"a\", days: [\"a\"], n: 0",
        r#"<Checkbox bind={local.b} label="Box" readOnly onChange={set(local.n, 1)} />
           <Switch bind={local.w} label="Switch" readOnly onChange={set(local.n, 2)} />
           <CheckboxGroup bind={local.days} label="Days" readOnly options={["a", "b"]} onChange={set(local.n, 3)} />"#,
    );
    let mut s = Shown::of(src);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    s.press("Checkbox", 0);
    s.press("Switch", 0);
    for b in of_role(&mut s, Role::CheckBox) {
        s.press_at(b.bounds().center());
    }
    assert_eq!(s.local("b"), Value::Bool(true));
    assert_eq!(s.local("w"), Value::Bool(false));
    assert_eq!(s.local("days"), list(&["a"]));
    assert_eq!(s.local("n"), Value::Num(0.0));
    assert_ne!(s.snap("Checkbox", 0).disabled(), Some(true));
}

/// Given read-only pickers and inputs that open or edit in parts, then each shows its value
/// as text in a box and opens nothing.
fn read_only_pickers_show_their_value_as_text() {
    let src = view(
        "m: \"2027-03\", tags: [\"red\", \"blue\"], code: \"1234\", c: \"green\"",
        r#"<MonthPicker bind={local.m} label="Month" readOnly />
           <TagInput bind={local.tags} label="Tags" readOnly />
           <CodeInput bind={local.code} length={4} label="Code" readOnly />
           <ColorPicker bind={local.c} label="Color" colors={["green", "blue"]} readOnly />"#,
    );
    let mut s = Shown::of(src);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    assert_eq!(s.shown("MonthPicker", 0), "March 2027");
    assert_eq!(s.shown("TagInput", 0), "red, blue");
    assert_eq!(s.shown("CodeInput", 0), "1234");
    assert_eq!(s.shown("ColorPicker", 0), "Green");
    assert_eq!(s.snap("TagInput", 0).label(), Some("Tags"));
}

/// Given a disabled field and a disabled form, then every control inside is disabled and a
/// press changes nothing; the field's help describes its group.
fn a_disabled_group_disables_its_children() {
    let src = view(
        "b: false, off: true, n: 0",
        r#"<Field label="Group" description="Both or none." disabled={local.off}><Checkbox bind={local.b} label="Box" /></Field>
           <Form disabled onSubmit={set(local.n, 1)}><Button type="submit">Go</Button></Form>"#,
    );
    let mut s = Shown::of(src);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    // The help describes the group the field draws.
    let group = of_role(&mut s, Role::Group);
    assert!(
        group
            .iter()
            .any(|g| g.label() == Some("Group") && g.description() == Some("Both or none."))
    );
    s.press("Checkbox", 0);
    assert_eq!(s.local("b"), Value::Bool(false));
    assert_eq!(s.snap("Checkbox", 0).disabled(), Some(true));
    assert_eq!(s.snap("Button", 0).disabled(), Some(true));
    s.set("local.off", Value::Bool(false));
    s.press("Checkbox", 0);
    assert_eq!(s.local("b"), Value::Bool(true));
}

/// Given a field with help, then the help stands under the label and above the control;
/// an optional field's label is followed by its mark; with labels="beside" the label stands
/// to the left of the control.
fn help_stands_under_the_label_and_labels_may_stand_beside() {
    let body = |labels: &str| {
        view(
            "s: \"a\"",
            &format!(
                r#"<Form{labels}><Select bind={{local.s}} label="Plan" description="Pick one." optional options={{["a", "b"]}} /></Form>"#
            ),
        )
    };
    let mut s = Shown::of(body(""));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let (label, help) = (
        part_at(&mut s, "field-label"),
        part_at(&mut s, "field-help"),
    );
    let control = of_role(&mut s, Role::ComboBox)[0].bounds();
    assert!(label.bottom() <= help.top() && help.bottom() <= control.top());
    let mark = part_at(&mut s, "field-mark");
    assert!(mark.left() > label.left() && mark.top() < help.top());
    let mut s = Shown::of(body(" labels=\"beside\""));
    let label = part_at(&mut s, "field-label");
    let control = of_role(&mut s, Role::ComboBox)[0].bounds();
    assert!(label.right() <= control.left(), "{label:?} {control:?}");
}

/// Given a vertical slider, then it stands taller than wide; given a read-only one, when
/// the keys move it, then its value stays.
fn a_vertical_slider_stands_upright_and_a_read_only_one_stays() {
    let src = view(
        "v: 40",
        r#"<Slider bind={local.v} label="Level" vertical readOnly />"#,
    );
    let mut s = Shown::of(src);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let slider = of_role(&mut s, Role::Slider).remove(0);
    let b = slider.bounds();
    assert!(b.size.height > b.size.width * 2., "{b:?}");
    s.tab();
    s.key("up");
    s.frames();
    assert_eq!(s.local("v"), Value::Num(40.0));
}

fn main() {
    runner::run(
        "read_only_groups",
        &[
            (
                "a_checkbox_group_keeps_a_list_of_the_ticked_values",
                a_checkbox_group_keeps_a_list_of_the_ticked_values,
            ),
            (
                "a_required_checkbox_group_stops_a_submit",
                a_required_checkbox_group_stops_a_submit,
            ),
            (
                "read_only_controls_keep_their_values",
                read_only_controls_keep_their_values,
            ),
            (
                "read_only_pickers_show_their_value_as_text",
                read_only_pickers_show_their_value_as_text,
            ),
            (
                "a_disabled_group_disables_its_children",
                a_disabled_group_disables_its_children,
            ),
            (
                "help_stands_under_the_label_and_labels_may_stand_beside",
                help_stands_under_the_label_and_labels_may_stand_beside,
            ),
            (
                "a_vertical_slider_stands_upright_and_a_read_only_one_stays",
                a_vertical_slider_stands_upright_and_a_read_only_one_stays,
            ),
        ],
    );
}
