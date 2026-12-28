// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the groups of menus and buttons may stand and what they hold: a `MenuGroup` in a
//! `Menu` or a `ContextMenu` (through `If` and `For`), its items checked as a menu's are, and
//! a `SplitButton` of one `Button` and then one `Menu`.

use views_catalog::check;

fn codes(body: &str) -> Vec<String> {
    let src = format!(r#"<View version="0.1" local={{{{ s: "a", n: 0 }}}}>{body}</View>"#);
    check(&src)
        .diagnostics
        .into_iter()
        .filter(|d| d.severity == views_ir::Severity::Error)
        .map(|d| d.code)
        .collect()
}

#[test]
fn a_menu_group_stands_in_a_menu_or_a_context_menu() {
    for body in [
        r#"<Menu label="M"><MenuGroup label="G"><MenuItem label="A" /><MenuRadio bind={local.s} options={["a"]} /></MenuGroup></Menu>"#,
        r#"<Menu label="M"><If when={true}><MenuGroup label="G"><For each={[1, 2]}><MenuItem label="A" /></For></MenuGroup></If></Menu>"#,
        r#"<ContextMenu><Text>Row</Text><MenuGroup label="G"><MenuItem label="A" /></MenuGroup></ContextMenu>"#,
        r#"<Menu label="M"><MenuGroup label="G"><Menu label="Sub"><MenuItem label="A" /></Menu></MenuGroup></Menu>"#,
    ] {
        assert!(codes(body).is_empty(), "{body}: {:?}", codes(body));
    }
    // Outside a menu the group is misplaced, and so are its items.
    assert_eq!(
        codes(r#"<MenuGroup label="G"><MenuItem label="A" /></MenuGroup>"#),
        ["misplaced", "misplaced"]
    );
    assert_eq!(
        codes(r#"<Menu label="M"><MenuGroup label="G"><Button>A</Button></MenuGroup></Menu>"#),
        ["invalid-child"]
    );
    assert_eq!(
        codes(
            r#"<Menu label="M"><MenuGroup label="G"><If when={true}><Text>A</Text></If></MenuGroup></Menu>"#
        ),
        ["invalid-child"]
    );
    assert_eq!(
        codes(r#"<Menu label="M"><MenuGroup><MenuItem label="A" /></MenuGroup></Menu>"#),
        ["missing-prop"]
    );
}

#[test]
fn a_split_button_holds_a_button_then_a_menu() {
    let good = r#"<SplitButton><Button>Save</Button><Menu label="More"><MenuItem label="Draft" /></Menu></SplitButton>"#;
    assert!(codes(good).is_empty(), "{:?}", codes(good));
    for bad in [
        r#"<SplitButton><Button>Save</Button></SplitButton>"#,
        r#"<SplitButton><Menu label="More"><MenuItem label="A" /></Menu><Button>Save</Button></SplitButton>"#,
        r#"<SplitButton><Button>A</Button><Button>B</Button></SplitButton>"#,
    ] {
        assert_eq!(codes(bad), ["invalid-child"], "{bad}");
    }
    assert_eq!(
        codes(r#"<ButtonGroup label="G"><Text>A</Text></ButtonGroup>"#),
        ["invalid-child"]
    );
}
