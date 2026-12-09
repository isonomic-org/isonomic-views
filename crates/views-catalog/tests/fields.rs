// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks on what stands around a form field: help text, the required mark and the error.

use views_catalog::{check, component};

fn codes(src: &str) -> Vec<String> {
    check(src).diagnostics.into_iter().map(|d| d.code).collect()
}

#[test]
fn fields_take_help_a_mark_and_an_error() {
    let view = |body: &str| {
        format!(
            r#"<View version="0.1" local={{{{ s: "", n: 0, d: null, tried: false }}}}>{body}</View>"#
        )
    };
    for tag in [
        "TextField",
        "TextArea",
        "NumberInput",
        "Select",
        "DatePicker",
        "TimePicker",
        "MonthPicker",
        "TagInput",
        "ColorPicker",
        "CodeInput",
    ] {
        let c = component(tag).expect(tag);
        for prop in ["description", "required", "error"] {
            assert!(c.props.iter().any(|p| p.name == prop), "{tag}.{prop}");
        }
    }
    for ok in [
        r#"<TextField bind={local.s} label="Name" required description="Shown to others." error={local.tried && local.s == "" ? "Enter a name." : null} />"#,
        r#"<NumberInput bind={local.n} required={local.tried} error="Too low" />"#,
        r#"<Select bind={local.s} options={["a", "b"]} description="Pick one" error={null} />"#,
        r#"<DatePicker bind={local.d} required error={local.d == null ? "Pick a day." : ""} />"#,
        r#"<Slider bind={local.n} description="From 0 to 100." />"#,
    ] {
        assert!(codes(&view(ok)).is_empty(), "{ok}: {:?}", codes(&view(ok)));
    }
    // A form in a dialog is its own form, also when the dialog stands in another form.
    let apart = r#"<Form><Dialog bind={local.ok} title="More"><Form><TextField bind={local.s} /><Button type="submit">Save</Button></Form></Dialog></Form>"#;
    assert!(codes(&view(apart)).is_empty(), "{:?}", codes(&view(apart)));
    for (bad, code) in [
        (r#"<Slider bind={local.n} error="No" />"#, "unknown-prop"),
        (r#"<Slider bind={local.n} required />"#, "unknown-prop"),
        (
            r#"<TextField bind={local.s} error={locals.s} />"#,
            "unknown-name",
        ),
    ] {
        assert_eq!(codes(&view(bad)), [code], "{bad}");
    }
    assert!(views_catalog::authoring_guide(&[]).contains("error={"));
}

#[test]
fn radios_stars_field_types_and_help_on_toggles() {
    let view = |body: &str| {
        format!(
            r#"<View version="0.1" local={{{{ plan: "m", stars: 0, pw: "", on: false, tried: false }}}}>{body}</View>"#
        )
    };
    for tag in ["RadioGroup", "Rating", "SegmentedControl"] {
        let c = component(tag).expect(tag);
        for prop in ["label", "description", "required", "error"] {
            assert!(c.props.iter().any(|p| p.name == prop), "{tag}.{prop}");
        }
    }
    for ok in [
        r#"<RadioGroup bind={local.plan} label="Plan" required options={[{label: "Monthly", value: "m", description: "Cancel any time."}, "Yearly"]} direction="horizontal" onChange={set(local.tried, true)} />"#,
        r#"<Rating bind={local.stars} max={10} label="How was it?" error={local.tried && local.stars == 0 ? "Pick a rating." : null} />"#,
        r#"<TextField bind={local.pw} type="password" label="Password" />"#,
        r#"<TextField bind={local.pw} type="email" error={isEmail(local.pw) ? null : "Enter an address."} />"#,
        r#"<TextField bind={local.pw} type="search" placeholder="Search" />"#,
        r#"<Checkbox bind={local.on} label="I agree" description="Read the terms first." error={local.tried && !local.on ? "Agree to go on." : null} />"#,
        r#"<Switch bind={local.on} label="Alerts" description="By email." />"#,
        r#"<SegmentedControl bind={local.plan} options={["m", "y"]} label="Billing" description="Change it later." />"#,
    ] {
        assert!(codes(&view(ok)).is_empty(), "{ok}: {:?}", codes(&view(ok)));
    }
    for (bad, code) in [
        (r#"<RadioGroup bind={local.plan} />"#, "missing-prop"),
        (
            r#"<RadioGroup bind={local.plan} options={["a"]} direction="diagonal" />"#,
            "bad-value",
        ),
        (
            r#"<TextField bind={local.pw} type="secret" />"#,
            "bad-value",
        ),
        (r#"<Rating bind={local.stars} max="lots" />"#, "bad-value"),
        (
            r#"<Switch bind={local.on} minLength={2} />"#,
            "unknown-prop",
        ),
    ] {
        assert_eq!(codes(&view(bad)), [code], "{bad}");
    }
    let guide = views_catalog::authoring_guide(&[]);
    for word in ["<RadioGroup", "<Rating", "type=\"password\"", "isEmail("] {
        assert!(guide.contains(word), "{word}");
    }
}

#[test]
fn a_form_groups_fields_and_its_buttons_belong_inside_it() {
    let view = |body: &str| {
        format!(r#"<View version="0.1" local={{{{ s: "", n: 0, ok: false }}}}>{body}</View>"#)
    };
    let form = component("Form").expect("Form");
    for prop in ["onSubmit", "onReset"] {
        assert!(form.props.iter().any(|p| p.name == prop), "{prop}");
    }
    let ok = r#"<Form onSubmit={call("save", {s: local.s})} onReset={set(local.n, 0)}><Card><TextField bind={local.s} required /></Card><Button type="submit">Save</Button><Button type="reset">Clear</Button><Button type="button" onClick={set(local.n, 1)}>Other</Button></Form>"#;
    assert!(codes(&view(ok)).is_empty(), "{:?}", codes(&view(ok)));
    for (bad, code) in [
        (r#"<Form><Card><Form></Form></Card></Form>"#, "misplaced"),
        (r#"<Button type="submit">Save</Button>"#, "misplaced"),
        (r#"<Button type="reset">Clear</Button>"#, "misplaced"),
        // A dialog or a popover is a surface of its own: its buttons are not the form's.
        (
            r#"<Form><Dialog bind={local.ok} title="More"><Button type="submit">Save</Button></Dialog></Form>"#,
            "misplaced",
        ),
        (
            r#"<Form><Popover label="More"><Button type="reset">Clear</Button></Popover></Form>"#,
            "misplaced",
        ),
        (
            r#"<Form><Button type="send">Save</Button></Form>"#,
            "bad-value",
        ),
        (r#"<Form onSubmit="save"></Form>"#, "bad-value"),
        (
            r#"<Form><TextField bind={local.s} minLength="two" /></Form>"#,
            "bad-value",
        ),
    ] {
        assert_eq!(codes(&view(bad)), [code], "{bad}");
    }
    let guide = views_catalog::authoring_guide(&[]);
    for word in ["<Form", r#"type="submit""#, "minLength", "maxLength"] {
        assert!(guide.contains(word), "{word}");
    }
    let rules = r#"<Form><TextField bind={local.s} type="email" required minLength={3} maxLength={80} /><TextArea bind={local.s} maxLength={280} /><NumberInput bind={local.n} min={1} max={10} /><Checkbox bind={local.ok} label="I agree" required /><Switch bind={local.ok} label="Alerts" required /><Button type="submit">Save</Button></Form>"#;
    assert!(codes(&view(rules)).is_empty(), "{:?}", codes(&view(rules)));
    for tag in ["TextField", "TextArea"] {
        let c = component(tag).expect(tag);
        for prop in ["minLength", "maxLength"] {
            assert!(c.props.iter().any(|p| p.name == prop), "{tag}.{prop}");
        }
    }
}

#[test]
fn a_select_takes_several_and_a_combobox_searches() {
    let view = |body: &str| {
        format!(
            r#"<View version="0.1" local={{{{ tags: [], city: null, many: false }}}}>{body}</View>"#
        )
    };
    let c = component("Combobox").expect("Combobox");
    for prop in [
        "bind",
        "options",
        "multiple",
        "label",
        "description",
        "required",
        "error",
        "placeholder",
        "empty",
        "disabled",
        "onChange",
    ] {
        assert!(c.props.iter().any(|p| p.name == prop), "Combobox.{prop}");
    }
    assert!(
        component("Select")
            .expect("Select")
            .props
            .iter()
            .any(|p| p.name == "multiple")
    );
    for ok in [
        r#"<Select multiple bind={local.tags} options={["a", "b"]} required />"#,
        r#"<Select multiple={local.many} bind={local.tags} options={["a", "b"]} onChange={set(local.many, len(event) > 1)} />"#,
        r#"<Combobox bind={local.city} options={[{label: "Oslo", value: "osl"}, "Rome"]} label="City" placeholder="Search" empty="No such city." />"#,
        r#"<Combobox multiple bind={local.tags} options={["a", "b"]} description="Any number." error={len(local.tags) > 3 ? "Three at most." : null} disabled={local.many} />"#,
        r#"<Form><Combobox bind={local.city} options={["Oslo"]} required /><Button type="submit">Go</Button></Form>"#,
    ] {
        assert!(codes(&view(ok)).is_empty(), "{ok}: {:?}", codes(&view(ok)));
    }
    for (bad, code) in [
        (r#"<Combobox bind={local.city} />"#, "missing-prop"),
        (
            r#"<Combobox bind={local.city} options={["a"]} onSubmit={set(local.many, true)} />"#,
            "unknown-prop",
        ),
        (
            r#"<Select bind={local.tags} options={["a"]} empty="None" />"#,
            "unknown-prop",
        ),
        (r#"<Combobox bind="city" options={["a"]} />"#, "bad-value"),
        (
            r#"<Combobox bind={local.city} options={["a"]}>text</Combobox>"#,
            "invalid-child",
        ),
    ] {
        assert_eq!(codes(&view(bad)), [code], "{bad}");
    }
    let guide = views_catalog::authoring_guide(&[]);
    assert!(guide.contains("<Combobox") && guide.contains("multiple"));
}

#[test]
fn times_ranges_of_days_and_tags_are_checked() {
    let view = |body: &str| {
        format!(
            r#"<View version="0.1" local={{{{ at: "09:30", stay: null, day: null, tags: [], wide: true }}}}>{body}</View>"#
        )
    };
    for (tag, props) in [
        (
            "TimePicker",
            &[
                "bind",
                "label",
                "description",
                "required",
                "error",
                "step",
                "hours",
                "min",
                "max",
                "disabled",
                "onChange",
            ][..],
        ),
        (
            "TagInput",
            &[
                "bind",
                "label",
                "description",
                "required",
                "error",
                "placeholder",
                "max",
                "disabled",
                "onChange",
            ][..],
        ),
        (
            "DatePicker",
            &["bind", "range", "min", "max", "required"][..],
        ),
    ] {
        let c = component(tag).expect(tag);
        for prop in props {
            assert!(c.props.iter().any(|p| p.name == *prop), "{tag}.{prop}");
        }
    }
    for ok in [
        r#"<TimePicker bind={local.at} label="Starts at" step={15} hours="12" min="09:00" max="17:00" />"#,
        r#"<TimePicker bind={local.at} required error={local.at < "09:00" ? "Too early." : null} onChange={set(local.wide, false)} />"#,
        r#"<DatePicker bind={local.stay} range min="2026-03-01" max="2026-03-31" />"#,
        r#"<DatePicker bind={local.stay} range={local.wide} required />"#,
        r#"<DatePicker bind={local.day} min="2026-03-01" />"#,
        r#"<TagInput bind={local.tags} label="Labels" placeholder="Add a label" max={5} />"#,
        r#"<Form><TagInput bind={local.tags} required /><TimePicker bind={local.at} required /><Button type="submit">Go</Button></Form>"#,
    ] {
        assert!(codes(&view(ok)).is_empty(), "{ok}: {:?}", codes(&view(ok)));
    }
    for (bad, code) in [
        (r#"<TimePicker bind={local.at} hours="13" />"#, "bad-value"),
        (
            r#"<TimePicker bind={local.at} options={["a"]} />"#,
            "unknown-prop",
        ),
        (r#"<TimePicker bind="at" />"#, "bad-value"),
        (
            r#"<DatePicker bind={local.day} min="2026-13-01" />"#,
            "bad-value",
        ),
        (r#"<DatePicker bind={local.day} max="soon" />"#, "bad-value"),
        (
            r#"<TagInput bind={local.tags} options={["a"]} />"#,
            "unknown-prop",
        ),
        (
            r#"<TagInput bind={local.tags}>text</TagInput>"#,
            "invalid-child",
        ),
    ] {
        assert_eq!(codes(&view(bad)), [code], "{bad}");
    }
    let guide = views_catalog::authoring_guide(&[]);
    assert!(guide.contains("<TimePicker") && guide.contains("<TagInput"));
}
