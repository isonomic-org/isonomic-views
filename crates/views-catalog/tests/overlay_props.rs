// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The validator on the props of the overlay and feedback components: a tooltip's text, the
//! size of a popover's button and of a spinner, the disabled flags of a menu and its items,
//! a callout's tones, and what a `Menu` may hold directly and through `If`, `Else` and `For`.

use views_catalog::{TONES, Type, check, component};

/// The diagnostic codes for `body` inside a view with a little local state.
fn codes(body: &str) -> Vec<String> {
    let src = format!(
        r#"<View version="0.1" local={{{{ n: 0, off: false, tip: "Saves", rows: [1, 2] }}}}>{body}</View>"#
    );
    check(&src)
        .diagnostics
        .into_iter()
        .map(|d| d.code)
        .collect()
}

#[track_caller]
fn clean(body: &str) {
    let got = codes(body);
    assert!(got.is_empty(), "{body}: {got:?}");
}

#[track_caller]
fn only(body: &str, code: &str) {
    assert_eq!(codes(body), [code], "{body}");
}

#[test]
fn tooltip_text_is_required_text() {
    clean(r#"<Tooltip text="Saves the row"><Button>Save</Button></Tooltip>"#);
    clean(r#"<Tooltip text={local.tip + " now"}><Button>Save</Button></Tooltip>"#);
    only(
        r#"<Tooltip><Button>Save</Button></Tooltip>"#,
        "missing-prop",
    );
    let text = component("Tooltip")
        .and_then(|c| c.prop("text"))
        .expect("text");
    assert!(text.required && text.ty == Type::Text, "{text:?}");
}

#[test]
fn popover_size_takes_three_sizes() {
    for size in ["sm", "md", "lg"] {
        clean(&format!(
            r#"<Popover label="More" size="{size}"><Text>Hi</Text></Popover>"#
        ));
    }
    only(
        r#"<Popover label="More" size="xl"><Text>Hi</Text></Popover>"#,
        "bad-value",
    );
}

#[test]
fn spinner_size_takes_three_sizes() {
    for size in ["sm", "md", "lg"] {
        clean(&format!(r#"<Spinner size="{size}" />"#));
    }
    only(r#"<Spinner size="xl" />"#, "bad-value");
}

#[test]
fn menu_disabled_is_true_or_false() {
    let menu =
        |props: &str| format!(r#"<Menu label="Actions" {props}><MenuItem label="Add" /></Menu>"#);
    clean(&menu("disabled"));
    clean(&menu("disabled={local.off}"));
    only(&menu(r#"disabled="yes""#), "bad-value");
}

#[test]
fn menu_item_disabled_is_true_or_false() {
    let item =
        |props: &str| format!(r#"<Menu label="Actions"><MenuItem label="Add" {props} /></Menu>"#);
    clean(&item("disabled"));
    clean(&item("disabled={local.n > 0}"));
    only(&item(r#"disabled="never""#), "bad-value");
}

#[test]
fn callout_tone_takes_the_six_tones() {
    assert_eq!(
        TONES,
        ["neutral", "info", "success", "warning", "danger", "accent"]
    );
    for t in TONES {
        clean(&format!(r#"<Callout tone="{t}">x</Callout>"#));
    }
    clean(r#"<Callout tone={local.n > 0 ? "success" : "danger"}>x</Callout>"#);
    only(r#"<Callout tone="loud">x</Callout>"#, "bad-value");
}

#[test]
fn a_menu_takes_items_and_dividers_directly_and_through_branches_and_loops() {
    clean(
        r#"<Menu label="A"><MenuItem label="x" /><Divider /><If when={local.n > 0}><MenuItem label="y" /><Divider /></If><Else><MenuItem label="z" /></Else><For each={local.rows} as="r"><MenuItem label={r} /></For></Menu>"#,
    );
    only(
        r#"<Menu label="A"><Button>x</Button></Menu>"#,
        "invalid-child",
    );
    only(r#"<Menu label="A">loose text</Menu>"#, "invalid-child");
    only(r#"<Row><MenuItem label="x" /></Row>"#, "misplaced");
    only(
        r#"<Popover label="P"><MenuItem label="x" /></Popover>"#,
        "misplaced",
    );
}

#[test]
fn anything_else_inside_a_branch_or_loop_in_a_menu_is_an_invalid_child() {
    only(
        r#"<Menu label="A"><If when={local.n > 0}><Button>x</Button></If></Menu>"#,
        "invalid-child",
    );
    only(
        r#"<Menu label="A"><If when={local.n > 0}><Divider /></If><Else><Text>x</Text></Else></Menu>"#,
        "invalid-child",
    );
    only(
        r#"<Menu label="A"><For each={local.rows} as="r"><For each={local.rows} as="q"><Button>x</Button></For></For></Menu>"#,
        "invalid-child",
    );
    only(
        r#"<Menu label="A"><If when={local.n > 0}>loose text</If></Menu>"#,
        "invalid-child",
    );
    // A branch in a container inside a popover is not in a menu: any child goes there.
    clean(r#"<Popover label="P"><If when={local.n > 0}><Button>x</Button></If></Popover>"#);
    // The rule reaches through branches and loops only, not through other containers.
    let mut found = codes(
        r#"<Menu label="A"><Row><If when={local.n > 0}><Button>x</Button></If></Row></Menu>"#,
    );
    found.dedup();
    assert_eq!(found, ["invalid-child"], "only the Row is reported");
}

/// A small deterministic generator: the same seed gives the same sequence.
struct Gen(u64);

impl Gen {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
}

/// 400 nestings of `If`, `Else` and `For` up to three deep around an item, a divider, a
/// button or a text, placed in a `Menu` or in a `Row`: an item or a divider in a menu is
/// clean, anything else in a menu is one `invalid-child`, an item outside a menu is
/// `misplaced`, and nothing else is reported.
#[test]
fn generated_menu_nestings_follow_the_rules() {
    let mut g = Gen(64);
    let leaves = [
        r#"<MenuItem label="x" />"#,
        "<Divider />",
        "<Button>x</Button>",
        "<Text>x</Text>",
    ];
    for case in 0..400 {
        let leaf = g.next(leaves.len());
        let mut body = leaves[leaf].to_string();
        for _ in 0..g.next(4) {
            body = match g.next(3) {
                0 => format!("<If when={{local.n > 0}}>{body}</If>"),
                1 => format!("<If when={{local.n > 0}}><Divider /></If><Else>{body}</Else>"),
                _ => format!(r#"<For each={{local.rows}} as="r">{body}</For>"#),
            };
        }
        let in_menu = g.next(2) == 0;
        let src = if in_menu {
            format!(r#"<Menu label="A">{body}</Menu>"#)
        } else {
            format!("<Row>{body}</Row>")
        };
        let want: &[&str] = match (in_menu, leaf) {
            (true, 0 | 1) => &[],
            (true, _) => &["invalid-child"],
            (false, 0) => &["misplaced"],
            (false, _) => &[],
        };
        assert_eq!(codes(&src), want, "case {case}: {src}");
    }
}
