// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where inline tags are allowed besides `Text`: a callout, list items, table columns, a
//! card's `Title`, and, without links, a badge, a button and a stat's `Label`. The validator,
//! the schema and the guide agree on each.

use views_catalog::{Children, authoring_guide, check, component, json_schema};

fn found(src: &str) -> Vec<(String, String)> {
    check(&format!(
        "<View version=\"0.1\" local={{{{ rows: [], n: 0 }}}}>{src}</View>"
    ))
    .diagnostics
    .into_iter()
    .map(|d| (d.code, d.message))
    .collect()
}

fn codes(src: &str) -> Vec<String> {
    found(src).into_iter().map(|d| d.0).collect()
}

/// Given each place written with style tags, expressions and (where allowed) links, when
/// checked, then nothing is reported.
#[test]
fn every_place_takes_its_inline_tags() {
    for src in [
        r#"<Callout title="Note">Pay <Strong>{local.n}</Strong> by <Link to="doc:a">the <Em>date</Em></Link>.</Callout>"#,
        r#"<Badge tone="success"><Strong>Paid</Strong> <Mono>v2</Mono> <Em><Underline>x</Underline></Em></Badge>"#,
        r#"<Button onClick={set(local.n, 1)}>Open <Strike>old</Strike> <Strong>new</Strong></Button>"#,
        r#"<List items={local.rows}><Strong>{item.name}</Strong> #{index} <Link onClick={set(local.n, index)}>go</Link></List>"#,
        r#"<Table rows={local.rows}><Column label="Who"><Mono>{row.id}</Mono> <Link to={row.url}>open</Link></Column></Table>"#,
        r#"<Card><Title>Plan <Em>Pro</Em> <Link to="doc:p">more</Link></Title><Text>x</Text></Card>"#,
        r#"<Stat value={1}><Label>Opened <Em>today</Em></Label><Chart type="sparkline" data={[{w: 1, v: 2}]} x="w" y="v" /></Stat>"#,
    ] {
        assert_eq!(found(src), vec![], "{src}");
    }
}

/// Given a link inside a badge, a button or a stat label, directly or inside a style tag,
/// when checked, then it is `invalid-child`, once.
#[test]
fn a_label_takes_no_link() {
    for (tag, src) in [
        ("Badge", r#"<Badge><Link to="a">x</Link></Badge>"#),
        (
            "Badge",
            r#"<Badge><Strong>a <Link to="a">x</Link></Strong></Badge>"#,
        ),
        (
            "Button",
            r#"<Button><Em><Link to="a">x</Link></Em></Button>"#,
        ),
        (
            "Label",
            r#"<Stat value={1}><Label><Link to="a">x</Link></Label></Stat>"#,
        ),
    ] {
        let d = found(src);
        assert_eq!(d.len(), 1, "{src}: {d:?}");
        assert_eq!(d[0].0, "invalid-child", "{src}");
        assert!(
            d[0].1.contains(&format!("<{tag}> takes no <Link>")),
            "{d:?}"
        );
    }
}

/// Given an element that is not an inline tag in one of these places, when checked, then it
/// is still `invalid-child`.
#[test]
fn other_elements_stay_invalid_children() {
    for src in [
        "<Callout><Badge>x</Badge></Callout>",
        "<Badge><Text>x</Text></Badge>",
        "<Button><Icon name=\"star\" /></Button>",
        "<List items={local.rows}><Text>{item}</Text></List>",
        "<Card><Title><Text>x</Text></Title></Card>",
    ] {
        assert_eq!(codes(src), ["invalid-child"], "{src}");
    }
}

/// Given inline tags beside a component in a table column, when checked, then each inline
/// tag is misplaced: only a column of text and inline tags is one paragraph per cell.
#[test]
fn a_column_mixing_components_and_inline_tags_is_reported() {
    let src = r#"<Table rows={local.rows}><Column label="x"><Strong>a</Strong><Badge>b</Badge></Column></Table>"#;
    assert_eq!(codes(src), ["misplaced"]);
    let ok = r#"<Table rows={local.rows}><Column label="x"><Text><Strong>a</Strong></Text><Badge>b</Badge></Column></Table>"#;
    assert_eq!(codes(ok), Vec::<String>::new());
}

/// Given a `Title` or `Label`: one per component, the prop it replaces is ignored with a
/// warning, outside its component it is misplaced, and a stat needs a label one way.
#[test]
fn title_and_label_parts_are_checked() {
    assert_eq!(
        codes("<Card title=\"a\"><Title>b</Title></Card>"),
        ["ignored-prop"]
    );
    assert_eq!(
        codes("<Card><Title>a</Title><Title>b</Title></Card>"),
        ["invalid-child"]
    );
    assert_eq!(codes("<Col><Title>a</Title></Col>"), ["misplaced"]);
    assert_eq!(codes("<Card><Label>a</Label></Card>"), ["misplaced"]);
    assert_eq!(
        codes("<Stat label=\"a\" value={1}><Label>b</Label></Stat>"),
        ["ignored-prop"]
    );
    assert_eq!(codes("<Stat value={1} />"), ["missing-prop"]);
    assert_eq!(
        codes("<Stat label=\"a\" value={1} />"),
        Vec::<String>::new()
    );
}

/// Given `item` read in a list's children, when checked, it is in scope; read in the list's
/// own props or outside, it is not.
#[test]
fn item_is_in_scope_only_in_a_lists_children() {
    assert_eq!(
        codes("<List items={local.rows}>{item.a} {index}</List>"),
        Vec::<String>::new()
    );
    assert_eq!(
        codes("<List items={local.rows} empty={item.a} />"),
        ["unknown-name"]
    );
    assert_eq!(codes("<Text>{item.a}</Text>"), ["unknown-name"]);
}

/// Given every prefix of a view using all these places, when each is checked, then none
/// panics.
#[test]
fn every_prefix_is_checked_without_a_panic() {
    let src = include_str!("../../../corpus/rich-labels.view");
    for (i, _) in src.char_indices() {
        let _ = check(&src[..i]);
    }
}

/// Given the catalog, the schema and the guide, when read, then they agree: labels take the
/// style tags without `Link`, the other places take every inline tag.
#[test]
fn catalog_schema_and_guide_agree() {
    let schema = json_schema();
    let defs = &schema["$defs"];
    let styled: Vec<&str> = defs["styled"]["anyOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["$ref"].as_str().unwrap())
        .collect();
    assert!(styled.contains(&"#/$defs/Strong"));
    assert!(!styled.contains(&"#/$defs/Link"));
    let guide = authoring_guide(&[]);
    for (tag, kids) in [
        ("Badge", Children::Styled),
        ("Button", Children::Styled),
        ("Label", Children::Styled),
        ("Callout", Children::Inline),
        ("List", Children::Inline),
        ("Title", Children::Inline),
    ] {
        let c = component(tag).unwrap();
        assert_eq!(c.children, kids, "{tag}");
        let want = match kids {
            Children::Styled => "#/$defs/styled",
            _ => "#/$defs/inline",
        };
        assert_eq!(defs[tag]["properties"]["children"]["items"]["$ref"], want);
        let line = guide
            .lines()
            .find(|l| l.starts_with(&format!("<{tag}>")))
            .unwrap();
        let said = match kids {
            Children::Styled => "text and inline tags except Link",
            _ => "text and inline tags",
        };
        assert!(line.contains(said), "{line}");
        assert_eq!(
            line.contains("except Link"),
            kids == Children::Styled,
            "{line}"
        );
    }
    let stat = &defs["Stat"]["properties"]["props"]["required"];
    assert_eq!(stat, &serde_json::json!(["value"]));
}
