// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The validator on layout props with a range or a shape: a `Grid` has 1 to 6 `cols`, and
//! the guide and schema document `Divider vertical`, `Row wrap`, `Col justify` and `View
//! title`.

use views_catalog::{authoring_guide, check, json_schema};
use views_ir::Severity;

fn view(body: &str) -> String {
    format!(r#"<View version="0.1" local={{{{ wide: true }}}}>{body}</View>"#)
}

fn clean(src: &str) {
    let r = check(src);
    assert!(
        r.ok && r.diagnostics.is_empty(),
        "{src}: {:?}",
        r.diagnostics
    );
}

/// Given `Grid` with `cols` 1 to 6, as a formula of digits or as text, when checked, then it
/// is clean; given 0, 7, -1, a fraction or `cols="9"`, then each is one `bad-value` warning
/// on `cols` that names the range.
#[test]
fn cols_takes_one_to_six() {
    for n in 1..=6 {
        clean(&view(&format!(
            "<Grid cols={{{n}}}><Text class=\"col-span-{n}\">x</Text></Grid>"
        )));
        clean(&view(&format!("<Grid cols=\"{n}\"><Text>x</Text></Grid>")));
    }
    for bad in ["{0}", "{7}", "{-1}", "{2.5}", "\"9\"", "{12}"] {
        let r = check(&view(&format!("<Grid cols={bad}><Text>x</Text></Grid>")));
        let found: Vec<_> = r
            .diagnostics
            .iter()
            .filter(|d| d.code == "bad-value")
            .collect();
        assert_eq!(found.len(), 1, "cols={bad}: {:?}", r.diagnostics);
        assert_eq!(found[0].severity, Severity::Warning, "cols={bad}");
        assert!(
            found[0].message.starts_with("cols:"),
            "{}",
            found[0].message
        );
        let hint = found[0].hint.as_deref().unwrap_or_default();
        assert!(hint.contains("1 to 6"), "{hint}");
    }
}

/// Given `cols` that reads state or picks by width, when checked, then it is clean: the
/// renderer keeps the number it gets to 1 to 6 when it draws.
#[test]
fn computed_cols_are_kept_to_the_range_when_drawn() {
    clean(&view(
        "<Grid cols={local.wide ? 4 : 2}><Text>x</Text></Grid>",
    ));
    clean(&view(
        "<Grid cols={{ base: 1, md: 2, lg: 4 }}><Text>x</Text></Grid>",
    ));
}

/// Given the guide and the schema, when read, then `Divider` documents the boolean
/// `vertical`, `Row` the boolean `wrap`, `Col` its four `justify` values and `View` its
/// `title`.
#[test]
fn the_guide_and_schema_document_the_layout_props() {
    let guide = authoring_guide(&[]);
    let block = |tag: &str| {
        guide
            .lines()
            .skip_while(|l| !l.contains(&format!("`{tag}`")) && !l.contains(&format!("<{tag}")))
            .take(8)
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert!(
        block("Divider").contains("vertical"),
        "{}",
        block("Divider")
    );
    assert!(block("Row").contains("wrap"), "{}", block("Row"));
    let schema = json_schema();
    let prop = |tag: &str, name: &str| {
        schema["$defs"][tag]["properties"]["props"]["properties"][name].clone()
    };
    assert!(prop("Divider", "vertical").is_object());
    assert!(prop("Row", "wrap").is_object());
    assert!(prop("View", "title").is_object());
    let justify = prop("Col", "justify").to_string();
    for v in ["start", "center", "end", "between"] {
        assert!(justify.contains(&format!("\"{v}\"")), "{justify}");
    }
    clean(&view(
        "<Row><Text>a</Text><Divider vertical /><Text>b</Text></Row>",
    ));
}
