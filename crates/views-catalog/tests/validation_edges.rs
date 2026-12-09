// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Edges of the validator: the root, literal types, scopes, bind paths and placement.

use views_catalog::check;
use views_ir::Severity;

fn view(body: &str) -> String {
    format!(r#"<View version="0.1">{body}</View>"#)
}

fn codes(src: &str) -> Vec<String> {
    check(src).diagnostics.into_iter().map(|d| d.code).collect()
}

fn body_codes(body: &str) -> Vec<String> {
    codes(&view(body))
}

#[test]
fn the_root_is_one_view_with_a_literal_version() {
    for empty in ["", "   \n\t"] {
        assert_eq!(codes(empty), ["empty"], "{empty:?}");
    }
    assert_eq!(codes("just words"), ["outside-root", "empty"]);
    assert_eq!(codes("<Row/>"), ["root-not-view"]);
    assert_eq!(codes(r#"<View version="0.2"/>"#), ["unsupported-version"]);
    assert_eq!(codes(r#"<View version=" 0.1"/>"#), ["unsupported-version"]);
    assert_eq!(
        codes(r#"<View version={"0.1"}/>"#),
        ["missing-version", "literal-required"]
    );
    assert_eq!(
        body_codes(r#"<View version="0.1"></View><Row><View/></Row>"#),
        ["nested-view", "nested-view"]
    );
    // A second root is dropped by the parser with a warning; what is left is a valid view.
    let r = check(r#"<View version="0.1"/><View version="9"><Nope/></View>"#);
    assert!(r.ok, "{:?}", r.diagnostics);
    assert_eq!(r.diagnostics.len(), 1);
    assert_eq!(r.diagnostics[0].code, "extra-root");
    assert_eq!(codes(r#"<!-- note --><View version="0.1"/>"#), [""; 0]);
}

#[test]
fn warnings_alone_leave_a_report_ok() {
    let r = check(&view(
        r#"<Text bogus="1">a</Text><Col>loose</Col><Button onClick={confirm({titel: "x"}); set(local.a, 1)}>b</Button>"#,
    ));
    assert!(r.ok, "{:?}", r.diagnostics);
    let found: Vec<_> = r.diagnostics.iter().map(|d| d.code.as_str()).collect();
    assert_eq!(found, ["unknown-prop", "bare-text", "bad-value"]);
    assert!(
        r.diagnostics
            .iter()
            .all(|d| d.severity == Severity::Warning)
    );
    assert_eq!(
        r.diagnostics[2].hint.as_deref(),
        Some("did you mean 'title'?")
    );
    assert_eq!(r.catalog, views_catalog::VERSION);
}

#[test]
fn literals_are_checked_against_the_prop_type() {
    for ok in [
        r#"<Button disabled>a</Button>"#,
        r#"<Button disabled="false">a</Button>"#,
        r#"<Button disabled={1}>a</Button>"#,
        r#"<Slider bind={local.x} min=" 3 " max="+4" step="0.5" />"#,
        r#"<Slider bind={local.x} min="-1e2" />"#,
        r#"<Col class="">x</Col>"#,
    ] {
        let c: Vec<_> = body_codes(ok)
            .into_iter()
            .filter(|c| c != "bare-text")
            .collect();
        assert!(c.is_empty(), "{ok}: {c:?}");
    }
    for bad in [
        r#"<Button disabled="">a</Button>"#,
        r#"<Button disabled="TRUE">a</Button>"#,
        r#"<Button disabled="1">a</Button>"#,
        r#"<Slider bind={local.x} step="" />"#,
        r#"<Slider bind={local.x} step="1,5" />"#,
        r#"<Slider bind={local.x} step="0x10" />"#,
        r#"<Badge tone="INFO">x</Badge>"#,
        r#"<Badge tone="">x</Badge>"#,
        r#"<Badge tone=" info">x</Badge>"#,
        r#"<Icon name="" />"#,
        r#"<Icon name="Star" />"#,
        r#"<Button onClick="set(local.x, 1)">a</Button>"#,
        r#"<Checkbox bind="local.x" />"#,
        r#"<For each="a,b"><Text>x</Text></For>"#,
    ] {
        assert_eq!(body_codes(bad), ["bad-value"], "{bad}");
    }
    // A prop written both ways is one parser warning, then checked as the one that won.
    assert_eq!(
        body_codes(r#"<Text bogus="1" bogus={2}>a</Text>"#),
        ["duplicate-attribute", "unknown-prop"]
    );
    // Prop names are case-sensitive, and the hint names the right spelling.
    let d = check(&view(r#"<Text Lines="3">a</Text>"#)).diagnostics;
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].hint.as_deref(), Some("did you mean 'lines'?"));
    // An event prop of another component is unknown here, not checked as actions.
    assert_eq!(
        body_codes(r#"<Text onClick={nonsense(1) +}>a</Text>"#),
        ["unknown-prop"]
    );
}

#[test]
fn class_is_literal_and_every_bad_word_is_reported() {
    assert_eq!(
        body_codes(r#"<Col class={"gap-3"}></Col>"#),
        ["literal-required"]
    );
    let d = check(&view(
        r#"<Col class="gap-3  gap--3 -3 - gap- GAP-3 w-9 p-[4px]	text-muted"></Col>"#,
    ))
    .diagnostics;
    let words: Vec<_> = d
        .iter()
        .map(|d| {
            assert_eq!(d.code, "bad-class");
            d.message.split('\'').nth(1).unwrap()
        })
        .collect();
    assert_eq!(
        words,
        ["gap--3", "-3", "-", "gap-", "GAP-3", "w-9", "p-[4px]"]
    );
}

#[test]
fn lines_is_checked_however_the_constant_is_written() {
    for ok in [
        r#"<Text lines={ 10 }>a</Text>"#,
        r#"<Text lines={10.0}>a</Text>"#,
        r#"<Text lines=" 1 ">a</Text>"#,
        r#"<Heading lines="10">a</Heading>"#,
        // Not a constant: checked when drawn.
        r#"<Text lines={5 + 6}>a</Text>"#,
        r#"<Text lines={(11)}>a</Text>"#,
    ] {
        assert!(body_codes(ok).is_empty(), "{ok}: {:?}", body_codes(ok));
    }
    for bad in [
        r#"<Text lines={ 11 }>a</Text>"#,
        r#"<Text lines={-1}>a</Text>"#,
        r#"<Text lines="10.5">a</Text>"#,
        r#"<Text lines="NaN">a</Text>"#,
        r#"<Text lines="inf">a</Text>"#,
        r#"<Text lines="-0">a</Text>"#,
        r#"<Heading lines="1e9">a</Heading>"#,
        r#"<Text lines="">a</Text>"#,
    ] {
        assert_eq!(body_codes(bad), ["bad-value"], "{bad}");
    }
    let d = check(&view(r#"<Text lines="0">a</Text>"#)).diagnostics;
    assert_eq!(
        d[0].hint.as_deref(),
        Some(&*format!(
            "use a whole number from 1 to {}",
            views_catalog::MAX_LINES
        ))
    );
    assert_eq!(views_catalog::clamp_lines(1.0), Some(1));
    assert_eq!(views_catalog::clamp_lines(10.0), Some(10));
    for wrong in [0.999, 10.000001, -0.0, f64::NEG_INFINITY, f64::MAX] {
        assert_eq!(views_catalog::clamp_lines(wrong), None, "{wrong}");
    }
}

#[test]
fn names_follow_the_enclosing_loops_and_lambdas() {
    let ok = r#"<For each={local.xs} as="row" index="i">
  <For each={row.kids} key={item.id}>
    <Text>{row.a}{i}{item}{index}</Text>
    <Checkbox bind={item.done} />
    <Text>{filter(row.kids, k => k.n > i)}{map(data.xs, (x, n) => x + n + index)}</Text>
  </For>
</For>"#;
    assert!(body_codes(ok).is_empty(), "{:?}", body_codes(ok));
    // A loop name may hide a scope; it reads as the loop variable and is reported.
    assert_eq!(
        body_codes(r#"<For each={data.xs} as="local"><Text>{local.x}</Text></For>"#),
        ["shadowed-name"]
    );
    for (bad, name) in [
        // A loop's own names are for its key and its children, not for `each`.
        (r#"<For each={item.kids}><Text>a</Text></For>"#, "item"),
        (
            r#"<For each={data.xs} as="row"><Text>{item}</Text></For>"#,
            "item",
        ),
        (
            r#"<For each={data.xs}><Text>a</Text></For><Text>{item}</Text>"#,
            "item",
        ),
        (
            r#"<For each={data.xs}><Text>a</Text></For><Text>{index}</Text>"#,
            "index",
        ),
        // A lambda's parameter ends with the lambda.
        (r#"<Text>{map(data.xs, x => x) + x}</Text>"#, "x"),
        (r#"<Text>{{a: b}}</Text>"#, "b"),
        (r#"<Text>{data.xs[n]}</Text>"#, "n"),
        (r#"<Text>{true ? 1 : nope}</Text>"#, "nope"),
        (r#"<Text>{-[1, nope].length}</Text>"#, "nope"),
        // `event` exists in handlers only.
        (r#"<Text>{event}</Text>"#, "event"),
        (r#"<Checkbox bind={local.a} label={event} />"#, "event"),
        (r#"<Button onClick={set(local.y, evnt)}>a</Button>"#, "evnt"),
        (
            r#"<Button onClick={remove(local.xs, i => i.id == item)}>a</Button>"#,
            "item",
        ),
    ] {
        let d = check(&view(bad)).diagnostics;
        assert_eq!(d.len(), 1, "{bad}: {d:?}");
        assert_eq!(d[0].code, "unknown-name", "{bad}");
        assert!(d[0].message.ends_with(&format!("'{name}'")), "{bad}: {d:?}");
    }
    assert_eq!(
        body_codes(r#"<Text>{nope(1)}</Text>"#),
        ["unknown-function"]
    );
    // A field or a record key with a function's or a scope's name is not a use of it.
    assert!(body_codes(r#"<Text>{data.nope.local}{{ nope: 1 }.nope}</Text>"#).is_empty());
}

#[test]
fn bind_takes_a_path_into_writable_state() {
    for ok in [
        r#"<Checkbox bind={local.a.b.c} />"#,
        r#"<Checkbox bind={shared.xs[0].done} />"#,
        r#"<Checkbox bind={local["a b"]} />"#,
        r#"<Checkbox bind={ local.a } />"#,
    ] {
        assert!(body_codes(ok).is_empty(), "{ok}: {:?}", body_codes(ok));
    }
    for bad in [
        r#"<Checkbox bind={data.x} />"#,
        r#"<Checkbox bind={request.x} />"#,
        r#"<Checkbox bind={!local.x} />"#,
        r#"<Checkbox bind={local.xs[-1]} />"#,
        r#"<Checkbox bind={local.xs[local.i]} />"#,
        r#"<Checkbox bind={local.a ? local.b : local.c} />"#,
        r#"<Checkbox bind={"local.x"} />"#,
        r#"<Checkbox bind={1} />"#,
    ] {
        assert_eq!(body_codes(bad), ["bad-bind"], "{bad}");
    }
    // Broken syntax is reported once, as syntax; an unknown root as a name and a bind.
    assert_eq!(body_codes(r#"<Checkbox bind={local.} />"#), ["expr-syntax"]);
    assert_eq!(
        body_codes(r#"<Checkbox bind={item.done} />"#),
        ["unknown-name", "bad-bind"]
    );
}

#[test]
fn menu_items_dialogs_and_popovers_are_placed_through_any_depth() {
    let ok = r#"<Menu label="m">
  <If when={local.a}><MenuItem label="a" /></If>
  <Else><For each={data.x}><If when={item}><MenuItem label="b" /></If></For></Else>
  <Divider />
</Menu>
<Dialog bind={local.d}><Popover label="p"><Text>x</Text></Popover></Dialog>
<Dialog bind={local.e}></Dialog>"#;
    assert!(body_codes(ok).is_empty(), "{:?}", body_codes(ok));
    for (bad, want) in [
        (
            r#"<If when={local.a}><MenuItem label="a" /></If>"#,
            vec!["misplaced"],
        ),
        (
            r#"<Menu label="m"><If when={local.a}><Row><MenuItem label="a" /></Row></If></Menu>"#,
            vec!["invalid-child", "misplaced"],
        ),
        (
            r#"<Menu label="m"><Text>x</Text>loose{local.a}</Menu>"#,
            vec!["invalid-child"; 3],
        ),
        (
            r#"<Popover label="p"><Row><If when={local.a}><Dialog bind={local.d}></Dialog></If></Row></Popover>"#,
            vec!["misplaced"],
        ),
        (
            r#"<Dialog bind={local.d}><Card><Tabs><Tab label="t"><Dialog bind={local.e}></Dialog></Tab></Tabs></Card></Dialog>"#,
            vec!["misplaced"],
        ),
        (
            r#"<Popover label="p"><Dialog bind={local.d}><Dialog bind={local.e}></Dialog></Dialog></Popover>"#,
            vec!["misplaced"; 2],
        ),
        (
            r#"<Popover label="p"><Col><Popover label="q"><Popover label="r"></Popover></Popover></Col></Popover>"#,
            vec!["misplaced"; 2],
        ),
        (
            r#"<Tabs><Tab label="a"><Text>t</Text></Tab>stray<Row/><If when={local.a}><Tab label="b"/></If></Tabs>"#,
            vec![
                "invalid-child",
                "invalid-child",
                "invalid-child",
                "misplaced",
            ],
        ),
        (
            r#"<Accordion><Tab label="a"/></Accordion>"#,
            vec!["invalid-child", "misplaced"],
        ),
    ] {
        assert_eq!(body_codes(bad), want, "{bad}");
    }
}
