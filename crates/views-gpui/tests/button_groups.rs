// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Groups in menus and of buttons, in a pane that contains its popups and in one whose popups
//! reach over the window: a `MenuGroup` under its heading, a `SplitButton` (a `Button` with
//! its `Menu` on a caret), a `ButtonGroup` named by its label, a disabled group, the link
//! look and the `label` that names an icon-only button.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod focus_support;
mod runner;

use field_support::*;
use focus_support::*;
use ui::Role;

fn snaps(s: &mut Shown, role: Role) -> Vec<ElementSnapshot> {
    s.window(|window, _| {
        ui::base::test_support::snapshots(window)
            .into_iter()
            .filter(|e| e.role() == Some(role) && e.visible())
            .collect()
    })
}

fn item_labels(s: &mut Shown) -> Vec<String> {
    let mut rows: Vec<ElementSnapshot> = s.window(|window, _| {
        ui::base::test_support::snapshots(window)
            .into_iter()
            .filter(|e| {
                matches!(e.role(), Some(Role::MenuItem | Role::MenuItemRadio)) && e.visible()
            })
            .collect()
    });
    rows.sort_by(|a, b| f32::from(a.bounds().top()).total_cmp(&f32::from(b.bounds().top())));
    rows.iter()
        .filter_map(|r| r.label().map(str::to_string))
        .collect()
}

const GROUPED: &str = r#"<View version="0.1" local={{ sort: "Name", n: 0 }}>
  <Menu label="View">
    <MenuGroup label="Sort by">
      <MenuRadio bind={local.sort} options={["Name", "Date"]} />
    </MenuGroup>
    <Divider />
    <MenuGroup label="Rows">
      <MenuItem label="Add" onClick={set(local.n, local.n + 1)} />
    </MenuGroup>
    <MenuGroup label="Nothing here">
      <If when={false}><MenuItem label="Hidden" /></If>
    </MenuGroup>
  </Menu>
</View>"#;

/// Given a menu with two groups, when it opens, then the items of both show under their
/// headings (over the window, the library's label lines); a contained menu reads each group
/// as a group named by its heading, a group with no items draws nothing, and the keys pass
/// over the headings.
fn a_menu_group_draws_its_heading_over_its_items() {
    for c in MODES {
        let mut s = shown(GROUPED, c);
        assert!(s.codes().is_empty(), "{:?}", s.codes());
        s.press("Menu", 0);
        // Over the window the library draws a heading as a line that cannot be chosen.
        let want: &[&str] = if c {
            &["Name", "Date", "Add"]
        } else {
            &["Sort by", "Name", "Date", "Rows", "Add"]
        };
        assert_eq!(item_labels(&mut s), want, "{}", mode(c));
        if c {
            let groups: Vec<String> = snaps(&mut s, Role::Group)
                .iter()
                .filter_map(|g| g.label().map(str::to_string))
                .collect();
            assert!(groups.contains(&"Sort by".into()), "{groups:?}");
            assert!(groups.contains(&"Rows".into()), "{groups:?}");
            assert!(!groups.contains(&"Nothing here".into()), "{groups:?}");
            // The keys start on "Name", the first item, and pass over the "Rows" heading.
            s.key("down");
            s.key("down");
            s.key("enter");
            next_frames(&mut s);
            assert_eq!(s.local("n"), Value::Num(1.0));
        }
    }
}

const SPLIT: &str = r#"<View version="0.1" local={{ saved: "" }}>
  <SplitButton>
    <Button variant="primary" onClick={set(local.saved, "now")}>Save</Button>
    <Menu label="More ways to save">
      <MenuItem label="Save as draft" onClick={set(local.saved, "draft")} />
    </Menu>
  </SplitButton>
</View>"#;

/// Given a split button, when its button is pressed, then the main action runs; when its
/// caret is pressed, then its menu opens and an item runs. The caret is named by the
/// menu's label and both halves stand in one group named by the button.
fn a_split_button_runs_its_action_or_opens_its_menu() {
    for c in MODES {
        let mut s = shown(SPLIT, c);
        assert!(s.codes().is_empty(), "{:?}", s.codes());
        s.press("Button", 0);
        assert_eq!(s.local("saved"), Value::str("now"), "{}", mode(c));
        let caret = s.snap("Menu", 0);
        assert_eq!(caret.label(), Some("More ways to save"), "{}", mode(c));
        let group = snaps(&mut s, Role::Group);
        assert!(
            group.iter().any(|g| g.label() == Some("Save")),
            "{}",
            mode(c)
        );
        s.press("Menu", 0);
        assert_eq!(item_labels(&mut s), ["Save as draft"], "{}", mode(c));
        if c {
            s.key("enter");
        } else {
            s.key("down");
            s.key("enter");
        }
        next_frames(&mut s);
        assert_eq!(s.local("saved"), Value::str("draft"), "{}", mode(c));
        // The two halves stand side by side.
        let (b, m) = (s.bounds("Button", 0), s.bounds("Menu", 0));
        assert!(m.left() >= b.right(), "{}", mode(c));
    }
}

const GROUP: &str = r#"<View version="0.1" local={{ n: 0, off: false }}>
  <ButtonGroup label="Counter" disabled={local.off}>
    <Button icon="plus" label="Add one" onClick={set(local.n, local.n + 1)} />
    <Button variant="link" onClick={set(local.n, 0)}>Reset</Button>
  </ButtonGroup>
</View>"#;

/// Given a button group, then it reads as a group named by its label, its icon-only button
/// is named by its own label, and its link-look button is still a button; when the group is
/// disabled, then its buttons take no press.
fn a_button_group_names_its_buttons_and_disables_them() {
    let mut s = Shown::of(GROUP);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let group = snaps(&mut s, Role::Group);
    assert!(group.iter().any(|g| g.label() == Some("Counter")));
    let add = s.snap("Button", 0);
    assert_eq!(add.label(), Some("Add one"));
    assert_eq!(add.role(), Some(Role::Button));
    assert_eq!(s.snap("Button", 1).role(), Some(Role::Button));
    s.press("Button", 0);
    s.press("Button", 0);
    assert_eq!(s.local("n"), Value::Num(2.0));
    s.press("Button", 1);
    assert_eq!(s.local("n"), Value::Num(0.0));
    s.set("local.off", Value::Bool(true));
    s.press("Button", 0);
    assert_eq!(s.local("n"), Value::Num(0.0), "a disabled group's button");
    assert_eq!(s.snap("Button", 0).disabled(), Some(true));
}

fn main() {
    runner::run(
        "button_groups",
        &[
            (
                "a_menu_group_draws_its_heading_over_its_items",
                a_menu_group_draws_its_heading_over_its_items,
            ),
            (
                "a_split_button_runs_its_action_or_opens_its_menu",
                a_split_button_runs_its_action_or_opens_its_menu,
            ),
            (
                "a_button_group_names_its_buttons_and_disables_them",
                a_button_group_names_its_buttons_and_disables_them,
            ),
        ],
    );
}
