// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The catalog side of the form controls: every control and prop a view may write is in the
//! catalog, the guide and the schema; odd values get a diagnostic.

use views_catalog::{authoring_guide, check, component, json_schema};

fn codes(src: &str) -> Vec<String> {
    check(src).diagnostics.into_iter().map(|d| d.code).collect()
}

fn view(body: &str) -> String {
    format!(
        "<View version=\"0.1\" local={{{{ s: \"\", n: 0, b: false, d: null, l: [] }}}}>{body}</View>"
    )
}

fn has(tag: &str, prop: &str) -> bool {
    component(tag).is_some_and(|c| c.props.iter().any(|p| p.name == prop))
}

/// The controls and the props each one has.
const PROPS: &[(&str, &str, &[&str])] = &[
    (
        "Button",
        "button",
        &[
            "disabled",
            "icon",
            "loading",
            "onClick",
            "onError",
            "onHover",
            "onSuccess",
            "size",
            "trailingIcon",
            "type",
            "variant",
            "label",
        ],
    ),
    (
        "TextField",
        "textbox",
        &[
            "bind",
            "description",
            "disabled",
            "error",
            "messages",
            "label",
            "maxLength",
            "minLength",
            "pattern",
            "onBlur",
            "onChange",
            "onFocus",
            "onSubmit",
            "placeholder",
            "readOnly",
            "required",
            "type",
            "optional",
        ],
    ),
    (
        "TextArea",
        "textbox",
        &[
            "bind",
            "description",
            "disabled",
            "error",
            "messages",
            "label",
            "maxLength",
            "minLength",
            "pattern",
            "onBlur",
            "onChange",
            "onFocus",
            "onSubmit",
            "placeholder",
            "readOnly",
            "required",
            "rows",
            "optional",
        ],
    ),
    (
        "NumberInput",
        "spinbutton",
        &[
            "bind",
            "description",
            "disabled",
            "error",
            "messages",
            "label",
            "max",
            "min",
            "onBlur",
            "onChange",
            "onFocus",
            "onSubmit",
            "prefix",
            "readOnly",
            "required",
            "step",
            "suffix",
            "optional",
        ],
    ),
    (
        "Checkbox",
        "checkbox",
        &[
            "bind",
            "description",
            "disabled",
            "error",
            "indeterminate",
            "messages",
            "label",
            "onChange",
            "required",
            "optional",
            "readOnly",
        ],
    ),
    (
        "Switch",
        "switch",
        &[
            "bind",
            "description",
            "disabled",
            "error",
            "messages",
            "label",
            "onChange",
            "required",
            "optional",
            "readOnly",
        ],
    ),
    (
        "Slider",
        "slider",
        &[
            "bind",
            "description",
            "disabled",
            "label",
            "marks",
            "max",
            "min",
            "onChange",
            "range",
            "showValue",
            "step",
            "readOnly",
            "vertical",
        ],
    ),
    (
        "Select",
        "combobox",
        &[
            "bind",
            "description",
            "disabled",
            "error",
            "messages",
            "label",
            "onChange",
            "options",
            "placeholder",
            "readOnly",
            "required",
            "optional",
        ],
    ),
    (
        "SegmentedControl",
        "radiogroup",
        &[
            "bind",
            "description",
            "disabled",
            "error",
            "messages",
            "label",
            "onChange",
            "options",
            "required",
            "optional",
            "readOnly",
        ],
    ),
    (
        "DatePicker",
        "combobox",
        &[
            "bind",
            "description",
            "disabled",
            "error",
            "messages",
            "label",
            "onChange",
            "placeholder",
            "readOnly",
            "required",
            "optional",
        ],
    ),
    (
        "RadioGroup",
        "radiogroup",
        &[
            "bind",
            "description",
            "direction",
            "disabled",
            "error",
            "messages",
            "label",
            "onChange",
            "options",
            "required",
            "optional",
            "readOnly",
        ],
    ),
    (
        "Rating",
        "slider",
        &[
            "bind",
            "description",
            "disabled",
            "error",
            "messages",
            "label",
            "max",
            "onChange",
            "required",
            "optional",
            "readOnly",
        ],
    ),
];

/// Given the catalog, when each of the twelve first controls is looked up,
/// then it is there with its role and with every prop it should have, and
/// `options` is required where the control has it.
#[test]
fn every_listed_control_and_prop_is_in_the_catalog() {
    for (tag, role, props) in PROPS {
        let c = component(tag).unwrap_or_else(|| panic!("{tag} is not in the catalog"));
        assert_eq!(c.role, *role, "{tag}");
        for p in *props {
            assert!(has(tag, p), "{tag}.{p}");
        }
        assert_eq!(
            c.props.len(),
            props.len() + extra(tag),
            "{tag} has props the table lacks"
        );
    }
    for tag in ["Select", "SegmentedControl", "RadioGroup"] {
        let c = component(tag).expect(tag);
        assert!(
            c.props.iter().any(|p| p.name == "options" && p.required),
            "{tag}.options"
        );
    }
}

/// Props outside that list (`Select multiple`; `DatePicker range`, `min`, `max`, `time`,
/// `hours`).
fn extra(tag: &str) -> usize {
    match tag {
        "Select" => 1,
        "DatePicker" => 5,
        _ => 0,
    }
}

/// Given the authoring guide and the schema made from the catalog, when they
/// are read, then every control is named in both, so a model is told about each.
#[test]
fn the_guide_and_the_schema_name_every_control() {
    let (guide, schema) = (authoring_guide(&[]), json_schema().to_string());
    let more = ["Combobox", "TimePicker", "TagInput"];
    for tag in PROPS.iter().map(|p| p.0).chain(more) {
        assert!(guide.contains(tag), "the guide does not name {tag}");
        assert!(
            schema.contains(&format!("\"{tag}\"")),
            "the schema does not name {tag}"
        );
    }
}

/// Given controls with no `bind`, with a `bind` that is not a path, and with
/// a path the declared state does not have, when the view is checked, then the first and
/// the third are accepted and the second is reported.
#[test]
fn a_bind_must_be_a_path_and_may_be_absent_or_undeclared() {
    assert!(codes(&view("<TextField label=\"Loose\" />")).is_empty());
    assert!(codes(&view("<TextField bind={local.later} />")).is_empty());
    assert!(!codes(&view("<TextField bind={local.s + \"x\"} />")).is_empty());
    assert!(!codes(&view("<Checkbox bind=\"local.b\" />")).is_empty());
}

/// Given a text field with each of its six kinds of text, with no kind, and
/// with `type="number"`, when the view is checked, then the six kinds and no kind are
/// accepted and `number` is reported as a bad value.
#[test]
fn a_text_field_takes_its_six_kinds_and_no_other() {
    for kind in ["text", "password", "email", "url", "tel", "search"] {
        let src = view(&format!("<TextField bind={{local.s}} type=\"{kind}\" />"));
        assert!(codes(&src).is_empty(), "{kind}: {:?}", codes(&src));
    }
    assert_eq!(
        codes(&view("<TextField bind={local.s} type=\"number\" />")),
        ["bad-value"]
    );
}

/// Given the catalog, when `DatePicker` is looked up, then it has `min`,
/// `max` and `range`, and a view that uses them is accepted.
#[test]
fn a_date_picker_has_min_max_and_range() {
    for p in ["min", "max", "range"] {
        assert!(has("DatePicker", p), "DatePicker {p}");
    }
    let src = view("<DatePicker bind={local.d} range min={today()} max={addDays(today(), 30)} />");
    assert!(codes(&src).is_empty(), "{:?}", codes(&src));
}

/// Given the catalog, when `Select`, `Combobox`, `TagInput` and `TimePicker`
/// are looked up, then `Select` and `Combobox` take `multiple`, `Combobox` takes `empty`,
/// `TagInput` takes `max`, and `TimePicker` takes `step`, `hours`, `min` and `max`.
#[test]
fn the_controls_built_since_the_table_are_in_the_catalog() {
    for (tag, props) in [
        ("Select", &["multiple"][..]),
        (
            "Combobox",
            &["multiple", "empty", "options", "placeholder"][..],
        ),
        ("TagInput", &["max", "placeholder", "bind"][..]),
        ("TimePicker", &["step", "hours", "min", "max"][..]),
    ] {
        for p in props {
            assert!(has(tag, p), "{tag}.{p}");
        }
    }
}

/// Given a text field with a pattern from the list and one with a pattern written as an
/// expression, when the view is checked, then the first is accepted and the second is a bad
/// value; a field's own words and a form that resets shared fields are accepted too.
#[test]
fn a_pattern_is_a_name_from_a_fixed_list() {
    let ok = view(
        "<Form resetShared><TextField bind={local.s} pattern=\"digits\" messages={{pattern: \"Digits, please.\"}} /></Form>",
    );
    assert!(codes(&ok).is_empty(), "{:?}", codes(&ok));
    let bad = view("<Form><TextField bind={local.s} pattern=\"[0-9]+\" /></Form>");
    assert_eq!(codes(&bad), ["bad-value"]);
    assert!(has("TextArea", "pattern") && has("Checkbox", "messages"));
}

#[test]
fn two_written_options_with_one_value_are_a_duplicate_key() {
    for body in [
        r#"<CheckboxGroup label="A" bind={local.l} options={["a", "a"]} />"#,
        r#"<RadioGroup label="A" bind={local.s} options={[1, "1"]} />"#,
        r#"<Select label="A" bind={local.s} options={[{label: "X", value: "x"}, {label: "Y", value: "x"}]} />"#,
        r#"<ToggleGroup label="A" bind={local.s} options={["b", {label: "b"}]} />"#,
    ] {
        let c = codes(&view(body));
        assert_eq!(
            c.iter().filter(|c| *c == "duplicate-key").count(),
            1,
            "{body}: {c:?}"
        );
        assert!(check(&view(body)).ok, "{body}");
    }
    for body in [
        r#"<CheckboxGroup label="A" bind={local.l} options={["a", "b"]} />"#,
        r#"<Select label="A" bind={local.s} options={[{label: "X", value: "x"}, {label: "x", value: "y"}]} />"#,
        r#"<CheckboxGroup label="A" bind={local.l} options={[local.s, local.s]} />"#,
    ] {
        assert!(
            !codes(&view(body)).contains(&"duplicate-key".into()),
            "{body}"
        );
    }
}

#[test]
fn a_field_both_required_and_optional_is_warned() {
    let c = codes(&view(
        r#"<TextField label="A" bind={local.s} required optional />"#,
    ));
    assert_eq!(c, ["ignored-prop"]);
    for body in [
        r#"<TextField label="A" bind={local.s} required />"#,
        r#"<TextField label="A" bind={local.s} required optional={false} />"#,
        r#"<TextField label="A" bind={local.s} required={false} optional />"#,
    ] {
        assert!(codes(&view(body)).is_empty(), "{body}");
    }
}
