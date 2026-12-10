// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the validator says about a `Table` with sorting, pages, row clicks and `Column`
//! children: the row and its position are in scope in cells and in `onRowClick`, and a
//! `Column` stands only directly inside a table.

use views_catalog::check;
use views_ir::Diagnostic;

fn diags(src: &str) -> Vec<Diagnostic> {
    check(src).diagnostics
}

fn codes(src: &str) -> Vec<String> {
    diags(src).into_iter().map(|d| d.code).collect()
}

#[test]
fn a_full_table_is_valid() {
    let src = r#"<View version="0.1" shared={{ orders: [], picked: null }}>
  <Table rows={shared.orders} sortable sort="-total" pageSize="10" key={row.id} onRowClick={set(shared.picked, row.id); set(shared.at, index)}>
    <Column key="name" label="Customer" />
    <Column key="total" label="Total" format="currency" align="right" />
    <Column key="note" sortable={false} />
    <Column label="Paid"><Checkbox bind={row.paid} label={"Paid " + index} /></Column>
    <Column label="Who">{row.first} {row.last}</Column>
  </Table>
  <Table rows={shared.orders} as="o" index="n" columns={[{key: "name", sortable: true}]} onRowClick={set(shared.picked, o.id + n)} />
</View>"#;
    let d = diags(src);
    assert!(d.is_empty(), "{d:?}");
}

#[test]
fn the_row_is_not_in_scope_outside_the_table() {
    let src = r#"<View version="0.1" shared={{ orders: [] }}>
  <Table rows={shared.orders}><Column key="a" /></Table>
  <Text>{row.name}</Text>
  <Table rows={shared.orders} as="o"><Column label="x"><Text>{row.name}</Text></Column></Table>
</View>"#;
    let c = codes(src);
    assert_eq!(
        c.iter().filter(|c| *c == "unknown-name").count(),
        2,
        "{c:?}"
    );
}

#[test]
fn a_column_stands_only_in_a_table_and_a_table_takes_only_columns() {
    let src = r#"<View version="0.1" shared={{ orders: [] }}>
  <Column key="a" />
  <Table rows={shared.orders}><Text>x</Text></Table>
</View>"#;
    let d = diags(src);
    let misplaced = d.iter().find(|d| d.code == "misplaced").expect("misplaced");
    assert!(
        misplaced
            .hint
            .as_deref()
            .is_some_and(|h| h.contains("<Col>")),
        "{misplaced:?}"
    );
    assert!(d.iter().any(|d| d.code == "invalid-child"), "{d:?}");
}

#[test]
fn table_props_are_checked() {
    let src = r#"<View version="0.1" shared={{ orders: [] }}>
  <Table rows={shared.orders} pageSize="many" sortable="sometimes"><Column key="a" align="middle" format="money" /></Table>
</View>"#;
    let c = codes(src);
    assert_eq!(c.iter().filter(|c| *c == "bad-value").count(), 4, "{c:?}");
}

#[test]
fn a_column_s_own_props_do_not_see_the_row_but_its_children_do() {
    // A `Column`'s `key`, `label` and `format` are read once for the table, so the row is
    // not in scope there; inside its cells it is.
    let src = r#"<View version="0.1" shared={{ orders: [] }}>
  <Table rows={shared.orders}>
    <Column key={row.key} label={row.name} format={index} />
    <Column label="Who"><Text>{row.name} {index}</Text></Column>
  </Table>
</View>"#;
    let d = diags(src);
    let unknown: Vec<_> = d.iter().filter(|d| d.code == "unknown-name").collect();
    assert_eq!(unknown.len(), 3, "{d:?}");
    assert!(
        unknown
            .iter()
            .all(|d| d.message.contains("row") || d.message.contains("index")),
        "{unknown:?}"
    );
}

#[test]
fn an_enclosing_for_is_still_in_scope_in_column_props() {
    let src = r#"<View version="0.1" shared={{ groups: [] }}>
  <For each={shared.groups}>
    <Table rows={item.orders}><Column key="name" label={item.title} /></Table>
  </For>
</View>"#;
    let d = diags(src);
    assert!(d.is_empty(), "{d:?}");
}

#[test]
fn filter_height_and_totals_are_table_props() {
    let src = r#"<View version="0.1" local={{ q: "" }} shared={{ orders: [] }}>
  <TextField label="Find" bind={local.q} />
  <Table rows={shared.orders} filter={local.q} height="sm" onRowClick={set(local.q, event.name)}>
    <Column key="customer.name" />
    <Column key="total" format="currency" total="sum" />
  </Table>
  <Table rows={shared.orders} filter="x" columns={[{key: "n", total: "avg"}]} />
</View>"#;
    let d = diags(src);
    assert!(d.is_empty(), "{d:?}");
    let bad = r#"<View version="0.1" shared={{ orders: [] }}>
  <Table rows={shared.orders} height="huge"><Column key="a" total="mean" /></Table>
</View>"#;
    let c = codes(bad);
    assert_eq!(c.iter().filter(|c| *c == "bad-value").count(), 2, "{c:?}");
}
