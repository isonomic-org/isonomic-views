// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use views_catalog::{
    COMMON_ICONS, COMPONENTS, Children, Type, authoring_guide, check, component, icons, is_icon,
    json_schema, suggest_icons,
};
use views_ir::Severity;

fn codes(src: &str) -> Vec<String> {
    check(src).diagnostics.into_iter().map(|d| d.code).collect()
}

#[test]
fn the_first_example_is_valid() {
    let src = r#"<View version="0.1" shared={{ seats: 25, price: 49 }}>
  <Col class="gap-3 p-4">
    <Heading>Seat cost calculator</Heading>
    <Slider bind={shared.seats} min={1} max={500} />
    <NumberInput bind={shared.price} prefix="$" />
    <Stat label="Annual cost" value={currency(shared.seats * shared.price * 12)} />
    <If when={shared.seats > 100}>
      <Callout tone="info">Volume pricing applies.</Callout>
    </If>
  </Col>
</View>"#;
    let r = check(src);
    assert!(r.ok && r.diagnostics.is_empty(), "{:?}", r.diagnostics);
}

#[test]
fn catalog_covers_the_first_component_list() {
    for tag in [
        "View",
        "Row",
        "Col",
        "Grid",
        "Card",
        "Tabs",
        "Accordion",
        "Divider",
        "Spacer",
        "ScrollArea",
        "Heading",
        "Text",
        "Markdown",
        "Code",
        "Badge",
        "Kbd",
        "Link",
        "Button",
        "TextField",
        "TextArea",
        "NumberInput",
        "Checkbox",
        "Switch",
        "Slider",
        "Select",
        "SegmentedControl",
        "DatePicker",
        "TimePicker",
        "MonthPicker",
        "TagInput",
        "ColorPicker",
        "CodeInput",
        "Stat",
        "Table",
        "List",
        "Progress",
        "Chart",
        "Icon",
        "Avatar",
        "Callout",
        "Tooltip",
        "Slot",
        "Skeleton",
        "Spinner",
        "If",
        "Else",
        "For",
    ] {
        assert!(component(tag).is_some(), "{tag}");
    }
    for c in COMPONENTS {
        assert!(!c.role.is_empty() && !c.doc.is_empty(), "{}", c.tag);
        if let Children::Only(t) = c.children {
            assert!(t.iter().all(|t| component(t).is_some()));
        }
        for p in c.props {
            if p.name.starts_with("on") {
                assert_eq!(p.ty, Type::Action, "{}.{}", c.tag, p.name);
            }
        }
        let r = check(&format!(
            "<View version=\"0.1\">{}</View>",
            if c.tag == "View" { "" } else { c.example }
        ));
        let errors: Vec<_> = r
            .diagnostics
            .iter()
            .filter(|d| {
                d.severity == Severity::Error
                    && !["unknown-name", "misplaced", "bad-bind"].contains(&d.code.as_str())
            })
            .collect();
        assert!(errors.is_empty(), "example of {}: {errors:?}", c.tag);
    }
}

#[test]
fn catches_what_a_model_gets_wrong() {
    let src = r##"<View>
  <Colum>
    <Row class="gap-3 p-[13px] bg-red-500" />
    <Slider bind={currency(shared.x)} max="lots" />
    <Badge tone="purple" color="#ff0000">x</Badge>
    <Button onClick={increment(local.n)} variant="huge">Go</Button>
    <Button onClick={set(data.x, 1)}>Bad</Button>
    <Text>{totl * 2}</Text>
    <Text>{sumof(shared.list)}</Text>
    <Stat value={1} />
    <Tab label="x" />
    <Avatar name="A" asset="https://example.com/a.png" />
    <Select bind={local.s} options="a,b" />
    <Icon name="sta" />
    <Divider>no kids</Divider>
    <For each={shared.items} as={x}><Text>{item.name}</Text></For>
    <Text>{1 +* 2}</Text>
  </Colum>
  <Col>loose text</Col>
</View>"##;
    let c = codes(src);
    for want in [
        "missing-version",
        "unknown-component",
        "bad-class",
        "bad-bind",
        "bad-value",
        "unknown-prop",
        "bad-action",
        "unknown-name",
        "unknown-function",
        "missing-prop",
        "misplaced",
        "url-not-allowed",
        "invalid-child",
        "literal-required",
        "expr-syntax",
        "bare-text",
    ] {
        assert!(c.iter().any(|x| x == want), "missing {want} in {c:?}");
    }
    let r = check(src);
    assert!(!r.ok);
    let json = serde_json::to_value(&r).unwrap();
    let first = &json["diagnostics"][0];
    assert!(
        first["code"].is_string() && first["severity"].is_string() && first["message"].is_string()
    );
    let hints: Vec<_> = r
        .diagnostics
        .iter()
        .filter_map(|d| d.hint.clone())
        .collect();
    assert!(hints.iter().any(|h| h.contains("<Column>")), "{hints:?}");
    assert!(hints.iter().any(|h| h.contains("'star'")), "{hints:?}");
}

#[test]
fn loop_variables_and_events_are_in_scope() {
    let src = r#"<View version="0.1" shared={{ todos: [] }}>
  <For each={shared.todos} as="t" key={t.id}>
    <Checkbox bind={t.done} label={t.title + " " + index} onChange={set(shared.last, event)} />
    <Button onClick={remove(shared.todos, x => x.id == t.id)}>x</Button>
  </For>
</View>"#;
    let r = check(src);
    assert!(r.ok && r.diagnostics.is_empty(), "{:?}", r.diagnostics);
}

#[test]
fn schema_and_guide_come_from_the_catalog() {
    let s = json_schema();
    for c in COMPONENTS {
        assert!(s["$defs"][c.tag].is_object(), "{}", c.tag);
    }
    assert_eq!(
        s["$defs"]["Slider"]["properties"]["props"]["properties"]["bind"]["$ref"],
        "#/$defs/expr"
    );
    assert_eq!(
        s["$defs"]["Badge"]["properties"]["props"]["properties"]["tone"]["anyOf"][0]["$ref"],
        "#/$defs/tone"
    );
    assert_eq!(s["$defs"]["tone"]["enum"][0], "neutral");
    let g = authoring_guide(&[("calc", "<View version=\"0.1\"></View>")]);
    for c in COMPONENTS {
        assert!(g.contains(&format!("<{}>", c.tag)), "{}", c.tag);
    }
    for f in views_expr::FUNCTIONS {
        assert!(g.contains(f.1));
    }
    assert!(g.contains("### calc"));
}

#[test]
fn the_icon_set_is_ordered_and_holds_the_common_names() {
    let all = icons();
    assert!(all.len() > 2000);
    assert!(
        all.windows(2).all(|w| w[0] < w[1]),
        "byte order, no repeats"
    );
    for n in all {
        assert!(
            n.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
            "{n}"
        );
    }
    for n in COMMON_ICONS {
        assert!(is_icon(n), "{n}");
    }
    assert!(COMMON_ICONS.windows(2).all(|w| w[0] < w[1]));
    assert!(!is_icon("Search") && !is_icon("") && !is_icon("search.svg"));
}

#[test]
fn a_wrong_icon_name_comes_back_with_near_names() {
    assert_eq!(suggest_icons("serch").first(), Some(&"search"));
    assert!(suggest_icons("trash-2").contains(&"trash-can"));
    assert!(suggest_icons("mail").len() <= 4);
    assert!(suggest_icons("zzzzqqq").is_empty());
    let r = check(r#"<View><Icon name="trash-2" /></View>"#);
    let d = r
        .diagnostics
        .iter()
        .find(|d| d.message.contains("not a known icon"))
        .expect("the wrong name is reported");
    assert!(d.hint.as_deref().unwrap_or_default().contains("trash-can"));
}

#[test]
fn the_schema_lists_the_icon_set_once() {
    let schema = serde_json::to_string(&json_schema()).unwrap();
    assert_eq!(schema.matches("\"trash-can\"").count(), 1);
    assert!(schema.contains("#/$defs/icon"));
}

#[test]
fn inline_tags_style_text_inside_a_sentence() {
    for tag in views_catalog::INLINE_TAGS {
        let c = component(tag).unwrap_or_else(|| panic!("{tag} is not in the catalog"));
        assert_eq!(c.children, Children::Inline, "{tag}");
    }
    let ok = r#"<View version="0.1" local={{ n: 3 }}>
  <Heading>Plan <Em>B</Em></Heading>
  <Text>Pay <Strong>{local.n} <Em>times</Em></Strong>, see <Link to="doc:a">the <Mono>terms</Mono></Link>
    or <Strike>skip</Strike> <Underline>it</Underline>.</Text>
  <Link to="doc:b">Alone</Link>
</View>"#;
    let r = check(ok);
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);

    let bad = r#"<View version="0.1">
  <Strong>loose</Strong>
  <Text><Badge>no</Badge></Text>
  <Text><Link to="a">x <Em><Link to="b">y</Link></Em></Link></Text>
  <Button><Strong>ok</Strong> <Link to="c">no</Link></Button>
</View>"#;
    let d = check(bad).diagnostics;
    let found: Vec<(&str, &str)> = d
        .iter()
        .map(|d| (d.code.as_str(), d.message.as_str()))
        .collect();
    assert_eq!(d.len(), 4, "{found:?}");
    assert!(found[0].0 == "misplaced" && found[0].1.contains("<Strong>"));
    assert!(found[1].0 == "invalid-child" && found[1].1.contains("<Badge>"));
    assert!(found[2].0 == "invalid-child" && found[2].1.contains("another <Link>"));
    assert!(found[3].0 == "invalid-child" && found[3].1.contains("<Button> takes no <Link>"));
}

#[test]
fn an_image_is_named_never_addressed() {
    let ok = r#"<View version="0.1" local={{ pick: "cover" }}>
  <Image asset="cover" alt="Cover" ratio="16/9" fit="contain" rounded="lg" caption="The cover" />
  <Image asset={local.pick} alt="Picked" height="sm" />
  <Avatar name="Ada" asset={local.pick} />
</View>"#;
    let r = check(ok);
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);

    let bad = r#"<View version="0.1">
  <Image asset="https://example.com/a.png" alt="By address" />
  <Image asset="../a.png" alt="By path" />
  <Image asset="cover" />
  <Image asset="cover" alt="Odd box" ratio="5/7" />
  <Image asset="cover" alt="Children">text</Image>
</View>"#;
    assert_eq!(
        codes(bad),
        [
            "url-not-allowed",
            "url-not-allowed",
            "missing-prop",
            "bad-value",
            "invalid-child"
        ]
    );
}

#[test]
fn a_class_can_turn_text_selection_off_and_on() {
    use views_catalog::{Utility, parse_class};
    let (utils, bad) = parse_class("select-none gap-2 select-text select-all");
    assert_eq!(bad, ["select-all"]);
    assert!(utils.contains(&Utility::SelectNone) && utils.contains(&Utility::SelectText));
    let ok = r#"<View version="0.1"><Row class="select-none"><Text>Draft</Text></Row></View>"#;
    assert!(codes(ok).is_empty(), "{:?}", codes(ok));
    assert!(views_catalog::authoring_guide(&[]).contains("select-none select-text"));
}

#[test]
fn text_is_clamped_to_a_whole_number_of_lines() {
    use views_catalog::{Utility, clamp_lines, parse_class};
    let view = |text: &str| format!(r#"<View version="0.1" local={{{{ n: 2 }}}}>{text}</View>"#);
    for ok in [
        r#"<Text lines={2} expandable more="More" less="Less">Long</Text>"#,
        r#"<Heading lines={1}>Long</Heading>"#,
        r#"<Text lines="3">Long</Text>"#,
        r#"<Text lines={local.n}>Computed, checked when drawn</Text>"#,
        r#"<Card class="line-clamp-2"><Text>Long</Text></Card>"#,
    ] {
        assert!(codes(&view(ok)).is_empty(), "{ok}: {:?}", codes(&view(ok)));
    }
    for (bad, code) in [
        (r#"<Text lines={0}>Long</Text>"#, "bad-value"),
        (r#"<Text lines={11}>Long</Text>"#, "bad-value"),
        (r#"<Text lines={1.5}>Long</Text>"#, "bad-value"),
        (r#"<Text lines="many">Long</Text>"#, "bad-value"),
        (r#"<Text class="line-clamp-9">Long</Text>"#, "bad-class"),
        (r#"<Badge lines={2}>New</Badge>"#, "unknown-prop"),
    ] {
        assert_eq!(codes(&view(bad)), [code], "{bad}");
    }
    assert_eq!(parse_class("line-clamp-6").0, [Utility::LineClamp(6)]);
    assert_eq!(clamp_lines(3.0), Some(3));
    for wrong in [0.0, -1.0, 2.5, 11.0, f64::NAN, f64::INFINITY] {
        assert_eq!(clamp_lines(wrong), None, "{wrong}");
    }
    assert!(views_catalog::authoring_guide(&[]).contains("line-clamp-N"));
}

#[test]
fn notify_and_confirm_are_checked_as_actions() {
    let view = |act: &str| {
        format!(
            r#"<View version="0.1" local={{{{ rows: [1], kind: "info" }}}}><Button onClick={{{act}}}>Go</Button></View>"#
        )
    };
    for ok in [
        r#"notify("Saved")"#,
        r#"notify("Saved", "success"); set(local.kind, "x")"#,
        r#"notify("Saved", local.kind)"#,
        r#"confirm("Remove the row?"); remove(local.rows, 0)"#,
        r#"confirm({title: "Remove?", text: "It cannot be undone.", ok: "Remove", cancel: "Keep", tone: "danger"}); reset()"#,
    ] {
        assert!(codes(&view(ok)).is_empty(), "{ok}: {:?}", codes(&view(ok)));
    }
    for (bad, code) in [
        (r#"notify("Saved", "loud")"#, "bad-value"),
        (r#"notify()"#, "bad-action"),
        (r#"notify("a", "info", 3)"#, "bad-action"),
        (r#"confirm("Sure?")"#, "bad-action"),
        (
            r#"confirm({text: "Sure?", tone: "red"}); reset()"#,
            "bad-value",
        ),
        (
            r#"confirm({text: "Sure?", yes: "Go"}); reset()"#,
            "bad-value",
        ),
        (r#"confirm("Sure?", "Really?"); reset()"#, "bad-action"),
        (r#"notfy("Saved")"#, "bad-action"),
        (r#"set(local.kind)"#, "bad-action"),
    ] {
        assert_eq!(codes(&view(bad)), [code], "{bad}");
    }
    let hint = views_catalog::check(&view(r#"notfy("Saved")"#)).diagnostics[0]
        .hint
        .clone();
    assert_eq!(hint.as_deref(), Some("did you mean notify()?"));
    let guide = views_catalog::authoring_guide(&[]);
    assert!(guide.contains("notify(text, tone?)") && guide.contains("confirm(text"));
}

#[test]
fn a_dialog_is_bound_to_state_and_not_nested() {
    let view = |body: &str| {
        format!(r#"<View version="0.1" local={{{{ open: false, name: "" }}}}>{body}</View>"#)
    };
    for ok in [
        r#"<Dialog bind={local.open} title="Add"><TextField bind={local.name} label="Name" /></Dialog>"#,
        r#"<Dialog bind={local.open} size="lg" dismissible={false} onClose={set(local.name, "")}><Text>Hi</Text></Dialog>"#,
        r#"<Card><Dialog bind={local.open}><Text>Hi</Text></Dialog></Card>"#,
    ] {
        assert!(codes(&view(ok)).is_empty(), "{ok}: {:?}", codes(&view(ok)));
    }
    for (bad, code) in [
        (
            r#"<Dialog title="Add"><Text>Hi</Text></Dialog>"#,
            "missing-prop",
        ),
        (
            r#"<Dialog bind={!local.open}><Text>Hi</Text></Dialog>"#,
            "bad-bind",
        ),
        (
            r#"<Dialog bind={local.open} size="huge"><Text>Hi</Text></Dialog>"#,
            "bad-value",
        ),
        (
            r#"<Dialog bind={local.open}><Col><Dialog bind={local.open}><Text>Hi</Text></Dialog></Col></Dialog>"#,
            "misplaced",
        ),
        (
            r#"<Text><Dialog bind={local.open}></Dialog></Text>"#,
            "invalid-child",
        ),
    ] {
        assert_eq!(codes(&view(bad)), [code], "{bad}");
    }
    assert!(views_catalog::authoring_guide(&[]).contains("Dialog"));
}

#[test]
fn menus_and_popovers_are_checked() {
    let view = |body: &str| {
        format!(r#"<View version="0.1" local={{{{ open: false, n: 0, rows: [1] }}}}>{body}</View>"#)
    };
    for ok in [
        r#"<Menu label="Actions" align="end"><MenuItem label="Add" icon="plus" onClick={set(local.n, 1)} /><Divider /><MenuItem label="Delete" tone="danger" disabled /></Menu>"#,
        r#"<Menu label="Rows"><For each={local.rows} as="r"><If when={r > 0}><MenuItem label={r} checked={r == local.n} /></If></For></Menu>"#,
        r#"<Popover label="Filters" width="lg" bind={local.open}><Checkbox bind={local.open} label="Open" /></Popover>"#,
        r#"<Dialog bind={local.open}><Popover label="More"><Text>Hi</Text></Popover></Dialog>"#,
    ] {
        assert!(codes(&view(ok)).is_empty(), "{ok}: {:?}", codes(&view(ok)));
    }
    for (bad, code) in [
        (r#"<Menu><MenuItem label="Add" /></Menu>"#, "missing-prop"),
        (
            r#"<Menu label="Actions"><Button>Add</Button></Menu>"#,
            "invalid-child",
        ),
        (r#"<Row><MenuItem label="Add" /></Row>"#, "misplaced"),
        (
            r#"<If when={local.open}><MenuItem label="Add" /></If>"#,
            "misplaced",
        ),
        (
            r#"<Menu label="Actions"><MenuItem label="Add" tone="loud" /></Menu>"#,
            "bad-value",
        ),
        (
            r#"<Popover label="A"><Popover label="B"><Text>Hi</Text></Popover></Popover>"#,
            "misplaced",
        ),
        (
            r#"<Popover label="A"><Dialog bind={local.open}><Text>Hi</Text></Dialog></Popover>"#,
            "misplaced",
        ),
        (
            r#"<Popover label="A" bind={local.n > 1}><Text>Hi</Text></Popover>"#,
            "bad-bind",
        ),
    ] {
        assert_eq!(codes(&view(bad)), [code], "{bad}");
    }
    let guide = views_catalog::authoring_guide(&[]);
    assert!(guide.contains("MenuItem") && guide.contains("Popover"));
}

#[test]
fn the_request_scope_is_known_and_read_only() {
    let view =
        |body: &str| format!(r#"<View version="0.1" local={{{{ rows: [] }}}}>{body}</View>"#);
    let ok = r#"<If when={request.orders.pending}><Spinner /></If><Text>{request.orders.error ?? ""}</Text>"#;
    assert!(codes(&view(ok)).is_empty(), "{:?}", codes(&view(ok)));
    assert_eq!(
        codes(&view(r#"<Text>{requests.orders.pending}</Text>"#)),
        ["unknown-name"]
    );
    assert_eq!(
        codes(&view(
            r#"<Switch bind={request.orders.pending} label="x" />"#
        )),
        ["bad-bind"]
    );
    assert_eq!(
        codes(&view(
            r#"<Button onClick={set(request.orders.pending, true)}>x</Button>"#
        )),
        ["bad-action"]
    );
    assert!(views_catalog::authoring_guide(&[]).contains("request.orders.pending"));
}
