// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! In a hidden window: the host's context. The engine's own words come from the host's
//! table, a table writes its cells in the reader's locale and currency, and a look the host
//! asks for is shown from the next frame, which the `host` scope then says.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod cell_support;
mod field_support;
mod runner;

use field_support::*;
use ui::Role;
use views_runtime::HostContext;

fn statuses(s: &mut Shown) -> Vec<String> {
    let mut out: Vec<String> =
        s.cx.update_window(s.h, |_, window, _| {
            ui::base::test_support::snapshots(window)
                .into_iter()
                .filter(|e| e.role() == Some(Role::Status))
                .filter_map(|e| e.label().map(str::to_string))
                .collect()
        })
        .expect("window");
    out.sort();
    out
}

/// Given a host that translates the engine's words, when an empty table and chart are
/// drawn, then they say the host's words; a word it left out stays English.
fn the_engines_words_come_from_the_host() {
    let ctx = HostContext::default()
        .with_locale("de")
        .with_word("table.empty", "Keine Zeilen.")
        .with_word("chart.empty", "Keine Daten");
    let mut s = Shown::with(
        r#"<View><Table rows={[]}><Column key="a" /></Table>
<Table rows={[{a: 1}]} filter="zz"><Column key="a" /></Table>
<Chart type="bar" data={[]} x="m" y="v" /></View>"#,
        FixtureHost::default().with_context(ctx),
    );
    assert_eq!(
        statuses(&mut s),
        ["Keine Daten", "Keine Zeilen.", "No rows match."]
    );
}

/// Given a German reader, when a table shows money in euros, a number and a missing value,
/// then each cell is written by German marks, with the euro's decimals and a dash.
fn table_cells_follow_the_readers_locale_and_currency() {
    let host = FixtureHost::default().with_context(HostContext::default().with_locale("de-DE"));
    let src = cell_support::view(
        "",
        r#"<Table rows={[{p: 1234.5, n: 9876.25}, {p: null, n: null}]}>
<Column key="p" format="currency" currency="EUR" />
<Column key="n" format="number" total="sum" />
</Table>"#,
    );
    let mut s = cell_support::Shown::hosted(
        &src,
        720.,
        900.,
        Limits::default(),
        MemoryStore::handle(),
        std::rc::Rc::new(host),
    );
    assert_eq!(
        s.lines(),
        [
            "p",
            "n",
            "1.234,50\u{a0}€",
            "9.876,25",
            "\u{2014}",
            "\u{2014}",
            "9.876,25"
        ]
    );
}

/// Given a host that asks for the dark look, when the view is drawn, then the app shows it
/// from the next frame and `host.dark` says so; a host that changes its mind is followed.
fn the_look_the_host_asks_for_is_shown_and_read() {
    let host = std::rc::Rc::new(
        FixtureHost::default().with_context(HostContext::default().with_dark(true)),
    );
    let src = cell_support::view(
        "",
        r#"<Text>{host.dark ? "dark" : "light"} {host.language}</Text>"#,
    );
    let mut s = cell_support::Shown::hosted(
        &src,
        720.,
        900.,
        Limits::default(),
        MemoryStore::handle(),
        host.clone(),
    );
    let dark = |s: &mut cell_support::Shown| s.cx.update(|cx| views_gpui::appearance(cx));
    assert_eq!(dark(&mut s), views_gpui::Appearance::Dark);
    assert_eq!(s.lines(), ["dark en"]);
    host.set_context(HostContext::default().with_dark(false).with_locale("fr"));
    s.cx.update_window(s.h, |_, w, _| w.refresh())
        .expect("window");
    s.frames();
    assert_eq!(dark(&mut s), views_gpui::Appearance::Light);
    assert_eq!(s.lines(), ["light fr"]);
}

/// Given a German reader, when a Stat shows a number and a list is cut at the list limit,
/// then the numbers take German marks and the line under the list says the host's word.
fn stats_and_a_cut_list_follow_the_readers_locale() {
    let ctx = HostContext::default()
        .with_locale("de-DE")
        .with_word("list.cut", "Die ersten {shown} von {all}.");
    let src = r#"<View version="0.1"><Stat label="Summe" value={1234.5} />
<For each={data.rows} as="i"><Text>{i}</Text></For></View>"#;
    let rows = Value::list((0..2500).map(|i| Value::Num(f64::from(i))).collect());
    let mut s = Shown::open(
        src,
        std::rc::Rc::new(
            FixtureHost::default()
                .with_context(ctx)
                .with_data("rows", rows),
        ),
        Limits::default().with_max_list(1000),
        900.0,
    );
    assert_eq!(s.shown("Stat", 0), "1.234,5");
    assert_eq!(s.shown("For", 0), "Die ersten 1.000 von 2.500.");
}

fn main() {
    runner::run(
        "host_context",
        &[
            (
                "the_engines_words_come_from_the_host",
                the_engines_words_come_from_the_host,
            ),
            (
                "table_cells_follow_the_readers_locale_and_currency",
                table_cells_follow_the_readers_locale_and_currency,
            ),
            (
                "stats_and_a_cut_list_follow_the_readers_locale",
                stats_and_a_cut_list_follow_the_readers_locale,
            ),
            (
                "the_look_the_host_asks_for_is_shown_and_read",
                the_look_the_host_asks_for_is_shown_and_read,
            ),
        ],
    );
}
