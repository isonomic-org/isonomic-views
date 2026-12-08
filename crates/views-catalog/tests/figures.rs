// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The catalog side of sparklines, value formats, chart colors, `ProgressRing`, a stat's
//! number change and null values.

use views_catalog::{check, component};

fn codes(body: &str) -> Vec<String> {
    let src = format!("<View version=\"0.1\" local={{{{ m: \"\" }}}}>\n{body}\n</View>");
    check(&src)
        .diagnostics
        .into_iter()
        .map(|d| d.code)
        .collect()
}

fn clean(body: &str) {
    let c = codes(body);
    assert!(c.is_empty(), "{body}: {c:?}");
}

const BAR: &str = r#"data={[{m: "Jan", r: 1, o: 2}]} x="m""#;

#[test]
fn a_sparkline_in_a_stat_is_valid() {
    clean(&format!(
        "<Stat label=\"R\" value={{1}}><Chart type=\"sparkline\" {BAR} y=\"r\" height=\"xs\" /></Stat>"
    ));
    clean(&format!(
        "<Chart type=\"sparkline\" {BAR} y={{[\"r\", \"o\"]}} />"
    ));
}

#[test]
fn a_stat_holds_only_charts() {
    let c = codes("<Stat label=\"R\" value={1}><Button>Go</Button></Stat>");
    assert!(c.contains(&"invalid-child".into()), "{c:?}");
}

#[test]
fn value_formats_and_colors_are_valid() {
    clean(&format!(
        "<Chart type=\"bar\" {BAR} y=\"r\" format=\"currency\" xFormat=\"date\" colors={{[\"chart-2\", \"chart-4\"]}} />"
    ));
    for f in ["number", "currency", "percent", "compact", "date"] {
        clean(&format!(
            "<Chart type=\"line\" {BAR} y=\"r\" format=\"{f}\" />"
        ));
    }
    let c = codes(&format!(
        "<Chart type=\"bar\" {BAR} y=\"r\" format=\"money\" />"
    ));
    assert!(c.contains(&"bad-value".into()), "{c:?}");
    let c = codes(&format!(
        "<Chart type=\"bar\" {BAR} y=\"r\" xFormat=\"time\" />"
    ));
    assert!(c.contains(&"bad-value".into()), "{c:?}");
}

#[test]
fn chart_colors_are_palette_names() {
    let c = codes(&format!(
        "<Chart type=\"bar\" {BAR} y=\"r\" colors={{[\"chart-2\", \"#ff0000\"]}} />"
    ));
    assert_eq!(c, ["bad-value"]);
}

#[test]
fn a_stat_takes_a_number_delta_with_a_format_and_a_tone() {
    clean("<Stat label=\"A\" value={1} delta=\"+4%\" />");
    clean("<Stat label=\"A\" value={1} delta={-3} />");
    clean("<Stat label=\"A\" value={1} delta={0.04} deltaFormat=\"percent\" deltaTone=\"info\" />");
    let c = codes("<Stat label=\"A\" value={1} delta={1} deltaFormat=\"money\" />");
    assert!(c.contains(&"bad-value".into()), "{c:?}");
    let c = codes("<Stat label=\"A\" value={1} delta={1} deltaTone=\"purple\" />");
    assert!(c.contains(&"bad-value".into()), "{c:?}");
}

#[test]
fn null_values_are_valid() {
    clean("<Stat label=\"A\" value={null} />");
    clean("<Progress value={null} label=\"Upload\" />");
    clean("<ProgressRing value={null} />");
}

#[test]
fn progress_ring_entry() {
    let c = component("ProgressRing").expect("ProgressRing in the catalog");
    assert_eq!(c.role, "progressbar");
    assert!(c.prop("value").is_some_and(|p| p.required));
    for p in ["label", "size", "tone"] {
        assert!(c.prop(p).is_some(), "{p}");
    }
}

#[test]
fn progress_ring_with_a_centre_is_valid() {
    clean("<ProgressRing value={40} size=\"lg\" label=\"Done\"><Text>40%</Text></ProgressRing>");
    let c = codes("<ProgressRing label=\"Done\" />");
    assert!(c.contains(&"missing-prop".into()), "{c:?}");
    let c = codes("<ProgressRing value={40} size=\"xl\" />");
    assert!(c.contains(&"bad-value".into()), "{c:?}");
}
