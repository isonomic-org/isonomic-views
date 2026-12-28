// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The validator on broken, cut-off, deep and large input, and the shape of the schema.

use std::collections::BTreeSet;

use serde_json::Value;
use views_catalog::{
    COMPONENTS, Children, INLINE_ATOMS, INLINE_TAGS, Type, UNIVERSAL, check, json_schema,
};
use views_ir::Severity;

/// A view that trips most checks at once, with text outside the ASCII range.
const NASTY: &str = r##"<View version="0.1" local={{ n: 1, xs: [] }}>
  <Colum><Row class="gap-3 p-[13px] ß-3" /></Colum>
  <Menu label="m"><If when={local.n}><MenuItem label="é" onClick={set(data.x, 1); confirm()} /></If><Else>x</Else></Menu>
  <Text lines={11}>naïve <Strong>{local.n +}</Strong> <Link to="a"><Em><Link to="b">→</Link></Em></Link> 日本語</Text>
  <For each={local.xs} as="x" key={x.id}><Checkbox bind={x.done} label={evnt} /><Else /></For>
  <Dialog bind={local.d}><Popover label="p"><Dialog bind={data.e} /></Popover></Dialog>
  <Image asset="data:image/png;base64,AAAA" /><Icon name="" /><Slider bind={!local.n} max="lots" />
  <Button onClick={notify("a", "loud"); nope(1); call("f", {}, request.r)} disabled="yes">Go</Button>
  <Timer every="1" onTick={open("doc:x")} /><Tabs>loose<Tab /></Tabs><Divider><Text>{{ a: [1, b] }.a[0]}</Text></Divider>
</View><View/>trailing"##;

#[test]
fn every_prefix_of_a_broken_view_is_checked_without_a_panic() {
    let full = check(NASTY);
    assert!(!full.ok);
    for want in [
        "unknown-component",
        "bad-class",
        "bad-action",
        "bad-value",
        "expr-syntax",
        "invalid-child",
        "unknown-name",
        "else-without-if",
        "misplaced",
        "bad-bind",
        "url-not-allowed",
        "missing-prop",
    ] {
        assert!(
            full.diagnostics.iter().any(|d| d.code == want),
            "missing {want}"
        );
    }
    for end in (0..=NASTY.len()).filter(|i| NASTY.is_char_boundary(*i)) {
        let r = check(&NASTY[..end]);
        assert_eq!(
            r.ok,
            !r.diagnostics.iter().any(|d| d.severity == Severity::Error),
            "prefix of {end} bytes"
        );
        assert!(
            r.diagnostics
                .iter()
                .all(|d| !d.code.is_empty() && !d.message.is_empty()),
            "prefix of {end} bytes"
        );
    }
}

#[test]
fn odd_characters_in_names_and_values_are_reported_not_fatal() {
    for body in [
        "<\u{0}/>",
        "<Ünï côdé=\"x\" />",
        "<Text \u{1F600}=\"x\">a</Text>",
        "<Icon name=\"\u{1F600}\u{1F600}\u{1F600}\" />",
        "<Badge tone=\"\u{202E}info\">x</Badge>",
        "<Col class=\"\u{3000}gap-\u{0663} é-é -\" />",
        "<Text>{\"\u{1F600}\" + ñ}</Text>",
        "<Button onClick={ñ(1); set(local.é, 1)}>a</Button>",
        "<Image asset=\"\u{feff}\" alt=\"\" />",
        "<Text lines=\"١٠\">a</Text>",
        "<A\u{301}\u{301}\u{301}/>",
        &"<Text>".repeat(40),
        &"</Text>".repeat(40),
        &format!("<Text {}=\"1\">a</Text>", "p".repeat(5000)),
        &format!("<{} />", "T".repeat(5000)),
        &format!("<Icon name=\"{}\" />", "star-".repeat(20)),
        &format!("<Col class=\"{}\" />", "gap-99 ".repeat(2000)),
        &format!("<Text>{{{}1}}</Text>", "1 + ".repeat(2000)),
        &format!("<Text>{{{}1{}}}</Text>", "(".repeat(500), ")".repeat(500)),
        &format!(
            "<Button onClick={{{}}}>a</Button>",
            "set(local.x, 1);".repeat(2000)
        ),
        &format!("<Button onClick={{{}}}>a</Button>", ";".repeat(5000)),
    ] {
        let r = check(&format!(r#"<View version="0.1">{body}</View>"#));
        let again = check(&format!(r#"<View version="0.1">{body}</View>"#));
        assert_eq!(
            serde_json::to_string(&r).unwrap(),
            serde_json::to_string(&again).unwrap()
        );
    }
}

#[test]
fn deep_and_wide_views_are_checked_within_the_limits() {
    let deep = format!(
        r#"<View version="0.1">{}<Text>{{item}}</Text>{}</View>"#,
        "<For each={data.xs}>".repeat(300),
        "</For>".repeat(300)
    );
    let r = check(&deep);
    assert!(!r.ok, "a view deeper than the limit is an error");
    let wide = format!(
        r#"<View version="0.1">{}</View>"#,
        r#"<Nope a="1" /><Text bogus>{nope}</Text>"#.repeat(3000)
    );
    let r = check(&wide);
    assert!(!r.ok);
    let nested = format!(
        r#"<View version="0.1">{}{}</View>"#,
        r#"<Dialog bind={local.d}><Popover label="p">"#.repeat(12),
        "</Popover></Dialog>".repeat(12)
    );
    let d = check(&nested).diagnostics;
    // Every Dialog but the first is inside a Dialog, every Popover but the first in one: two
    // mistakes made 11 times each, each reported once with its count.
    let misplaced: Vec<&str> = d
        .iter()
        .filter(|d| d.code == "misplaced")
        .map(|d| d.message.as_str())
        .collect();
    assert_eq!(misplaced.len(), 2, "{d:?}");
    assert!(
        misplaced
            .iter()
            .all(|m| m.ends_with("(and 10 more like it)")),
        "{d:?}"
    );
}

#[test]
fn checking_is_the_same_on_every_thread_and_every_time() {
    let want = serde_json::to_string(&check(NASTY)).unwrap();
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let want = want.clone();
            std::thread::spawn(move || {
                for _ in 0..20 {
                    assert_eq!(serde_json::to_string(&check(NASTY)).unwrap(), want);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    // A diagnostic on a node carries that node and a span inside the source.
    let r: Value = serde_json::from_str(&want).unwrap();
    assert_eq!(r["ok"], false);
    assert_eq!(r["catalog"], views_catalog::VERSION);
    for d in r["diagnostics"].as_array().unwrap() {
        assert!(
            ["error", "warning", "info"].contains(&d["severity"].as_str().unwrap()),
            "{d}"
        );
        if let Some(end) = d["span"]["end"].as_u64() {
            assert!(d["span"]["start"].as_u64().unwrap() <= end, "{d}");
            assert!(end as usize <= NASTY.len(), "{d}");
        }
    }
}

fn refs(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(m) => {
            for (k, v) in m {
                match v {
                    Value::String(s) if k == "$ref" => {
                        out.insert(s.clone());
                    }
                    _ => refs(v, out),
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|v| refs(v, out)),
        _ => {}
    }
}

#[test]
fn the_schema_is_closed_and_follows_each_prop() {
    let s = json_schema();
    let defs = s["$defs"].as_object().unwrap();
    let mut all = BTreeSet::new();
    refs(&s, &mut all);
    for r in &all {
        let name = r.strip_prefix("#/$defs/").unwrap_or_else(|| panic!("{r}"));
        assert!(defs.contains_key(name), "{r} points nowhere");
    }
    assert_eq!(s["$ref"], "#/$defs/View");
    assert_eq!(
        defs.len(),
        COMPONENTS.len() + 9 + UNIVERSAL.len(),
        "one per component, then expr, text, icon, tone, color, child, branch, inline, styled, \
         and one per prop every element accepts"
    );
    assert!(defs.contains_key("branch"), "children of If, Else and For");

    for c in COMPONENTS {
        let def = &defs[c.tag];
        assert_eq!(def["properties"]["type"]["const"], c.tag);
        assert_eq!(def["additionalProperties"], false, "{}", c.tag);
        let props = &def["properties"]["props"];
        assert_eq!(props["additionalProperties"], false, "{}", c.tag);
        let listed = props["properties"].as_object().unwrap();
        let own = |n: &str| c.props.iter().any(|p| p.name == n);
        let shadowed = UNIVERSAL.iter().filter(|u| own(u.name)).count();
        assert_eq!(
            listed.len(),
            c.props.len() + UNIVERSAL.len() - shadowed,
            "{}",
            c.tag
        );
        let required: Vec<&str> = props["required"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let want: Vec<&str> = c
            .props
            .iter()
            .filter(|p| p.required)
            .map(|p| p.name)
            .collect();
        assert_eq!(required, want, "{}", c.tag);
        // A component's own prop wins over a universal one of the same name.
        let universal = UNIVERSAL.iter().filter(|u| !own(u.name));
        for p in c.props.iter().chain(universal) {
            // A prop every element accepts is written once in `$defs` under its name.
            let ps = match listed[p.name]["$ref"].as_str() {
                Some(r) if r == format!("#/$defs/{}", p.name) => &defs[p.name],
                _ => &listed[p.name],
            };
            let at = format!("{}.{}", c.tag, p.name);
            assert_eq!(ps["description"], p.doc, "{at}");
            assert_eq!(ps["x-type"], p.ty.describe(), "{at}");
            let expr_only = matches!(
                p.ty,
                Type::List | Type::Record | Type::Any | Type::Bind(_) | Type::Action
            );
            if expr_only {
                assert_eq!(ps["$ref"], "#/$defs/expr", "{at}");
            } else if p.literal_only {
                assert!(
                    ps.get("anyOf").is_none() && ps.get("$ref") != Some(&"#/$defs/expr".into()),
                    "{at}"
                );
            } else {
                assert_eq!(ps["anyOf"][1]["$ref"], "#/$defs/expr", "{at}");
            }
        }
        let kids = &def["properties"]["children"];
        match c.children {
            Children::None => assert_eq!(kids["maxItems"], 0, "{}", c.tag),
            Children::Text => assert_eq!(kids["items"]["anyOf"].as_array().unwrap().len(), 2),
            Children::Inline => assert_eq!(kids["items"]["$ref"], "#/$defs/inline", "{}", c.tag),
            Children::Styled => assert_eq!(kids["items"]["$ref"], "#/$defs/styled", "{}", c.tag),
            // `If`, `Else` and `For` also take a `MenuItem`, for a menu built from them, and a
            // `ContextMenu` takes its items.
            Children::Any if matches!(c.tag, "If" | "Else" | "For" | "ContextMenu") => {
                assert_eq!(kids["items"]["$ref"], "#/$defs/branch", "{}", c.tag)
            }
            Children::Any => assert_eq!(kids["items"]["$ref"], "#/$defs/child", "{}", c.tag),
            Children::Only(tags) => {
                let got: Vec<String> = kids["items"]["anyOf"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v["$ref"].as_str().unwrap().replace("#/$defs/", ""))
                    .collect();
                assert_eq!(got, tags, "{}", c.tag);
            }
            other => panic!(
                "{}: a children policy this test does not know: {other:?}",
                c.tag
            ),
        }
    }

    let names = |key: &str| -> Vec<String> {
        defs[key]["anyOf"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["$ref"].as_str().unwrap().replace("#/$defs/", ""))
            .collect()
    };
    let mut inline: Vec<String> = (INLINE_TAGS.iter().chain(INLINE_ATOMS))
        .map(|t| t.to_string())
        .collect();
    inline.extend(["text".to_string(), "expr".to_string()]);
    assert_eq!(names("inline"), inline);
    let child = names("child");
    assert!(!child.contains(&"View".to_string()));
    for c in COMPONENTS.iter().filter(|c| c.tag != "View") {
        // What may stand only in one parent is not a child of any container.
        assert_eq!(
            child.contains(&c.tag.to_string()),
            c.parent.is_none(),
            "{}",
            c.tag
        );
    }
    assert_eq!(
        serde_json::to_string(&s).unwrap(),
        serde_json::to_string(&json_schema()).unwrap()
    );
}
