// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The validator on a `DialogFooter`: it stands directly in a `Dialog` and holds any content.

use views_catalog::{authoring_guide, check, component};

fn codes(body: &str) -> Vec<String> {
    let src = format!(r#"<View version="0.1" local={{{{ open: false }}}}>{body}</View>"#);
    check(&src)
        .diagnostics
        .into_iter()
        .map(|d| d.code)
        .collect()
}

#[test]
fn a_dialog_footer_stands_in_a_dialog() {
    let ok = r#"<Dialog bind={local.open} title="Add"><Text>Body</Text><DialogFooter><Button>Cancel</Button><Button variant="primary">Add</Button></DialogFooter></Dialog>"#;
    assert!(codes(ok).is_empty(), "{:?}", codes(ok));
    assert_eq!(
        codes(r#"<Card><DialogFooter><Button>Add</Button></DialogFooter></Card>"#),
        ["misplaced"]
    );
    assert!(component("DialogFooter").is_some());
    assert!(authoring_guide(&[]).contains("DialogFooter"));
}
