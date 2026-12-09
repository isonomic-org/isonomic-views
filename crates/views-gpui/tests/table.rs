// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for `Table`: a press on a sortable header sorts up, down and back; the
//! `sort` prop sets the first order; pages step with their buttons, which switch off at the
//! ends; a press on a row runs `onRowClick` with the row in scope; and a component in a
//! `Column` cell writes through its row without counting as a press on the row.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets,
    px, size,
    test::{ElementSnapshot, TestWindowExt},
};
use views_expr::Value;
use views_gpui::{TablePart, TableView, ViewPane};
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, Frame, MemoryStore, SharedHandle, Sort};

const SRC: &str = r#"<View version="0.1" local={{ picked: null, at: null, clicks: 0 }} shared={{ items: [
  {id: "a", name: "Pear", price: 3, done: false},
  {id: "b", name: "apple", price: 12, done: false},
  {id: "c", name: "Fig", price: 7, done: false},
  {id: "d", name: "kiwi", price: 1, done: false},
  {id: "e", name: "Date", price: 9, done: false}
] }}>
  <Table rows={shared.items} sortable columns={["name", {key: "price", align: "right"}, {key: "id", sortable: false}]} />
  <Table rows={shared.items} sort="-price" pageSize="2" key={row.id} onRowClick={set(local.picked, row.id); set(local.at, index); set(local.clicks, local.clicks + 1)}>
    <Column key="name" label="Name" sortable />
    <Column key="price" label="Price" />
    <Column label="Done"><Button onClick={set(row.done, true)}>Done</Button></Column>
  </Table>
  <Table rows={[]} empty="Nothing yet." pageSize="2" />
</View>"#;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn of(src: &'static str) -> Self {
        Self::with(src, Limits::default(), MemoryStore::handle())
    }

    fn with(src: &'static str, limits: Limits, store: SharedHandle) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let host = Rc::new(FixtureHost::default());
        let (h, pane) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(720.), px(900.)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| ViewPane::with_host(src, host, store, limits)),
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane };
        s.frames();
        s
    }

    fn frames(&mut self) {
        for _ in 0..4 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    fn window<R>(&mut self, act: impl FnOnce(&mut ui::Window, &mut ui::App) -> R) -> R {
        let r = self
            .cx
            .update_window(self.h, |_, window, cx| act(window, cx))
            .expect("window");
        self.frames();
        r
    }

    fn get(&mut self, path: &[&str]) -> Value {
        let pane = self.pane.clone();
        let path: Vec<String> = path.iter().map(|s| s.to_string()).collect();
        self.cx.update(|cx| pane.read(cx).runtime().get(&path))
    }

    fn node(&mut self, tag: &str, nth: usize) -> NodeId {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let doc = pane.read(cx).runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == tag)
                .nth(nth)
                .expect("node")
        })
    }

    fn id(&mut self, nth: usize, part: TablePart) -> ui::ElementId {
        let (pane, id) = (self.pane.clone(), self.node("Table", nth));
        self.cx
            .update(|cx| pane.read(cx).table_part_id(id, &Frame::root(), part))
    }

    fn press(&mut self, nth: usize, part: TablePart) {
        let id = self.id(nth, part);
        self.window(|window, cx| window.click(id, cx));
    }

    fn part(&mut self, nth: usize, part: TablePart) -> Option<ElementSnapshot> {
        let id = self.id(nth, part);
        self.window(|window, _| window.try_find(id))
    }

    fn off(&mut self, nth: usize, part: TablePart) -> bool {
        self.part(nth, part).expect("part").disabled() == Some(true)
    }

    fn view(&mut self, nth: usize) -> Option<TableView> {
        let (pane, id) = (self.pane.clone(), self.node("Table", nth));
        self.cx.update(|cx| pane.read(cx).table_view(id))
    }

    fn rows(&mut self, nth: usize) -> Vec<usize> {
        self.view(nth).expect("table").rows
    }

    fn shown(&mut self, nth: usize) -> String {
        let (pane, id) = (self.pane.clone(), self.node("Table", nth));
        self.cx
            .update(|cx| pane.read(cx).shown(id).unwrap_or_default().to_string())
    }
}

fn by(key: &str, desc: bool) -> Option<Sort> {
    Some(Sort {
        key: key.into(),
        desc,
    })
}

fn a_header_press_sorts_up_then_down_then_back() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.rows(0), vec![0, 1, 2, 3, 4]);
    assert_eq!(s.view(0).expect("table").sort, None);
    s.press(0, TablePart::Header(0));
    // apple, Date, Fig, kiwi, Pear: case does not count.
    assert_eq!(s.rows(0), vec![1, 4, 2, 3, 0]);
    assert_eq!(s.view(0).expect("table").sort, by("name", false));
    s.press(0, TablePart::Header(0));
    assert_eq!(s.rows(0), vec![0, 3, 2, 4, 1]);
    s.press(0, TablePart::Header(0));
    assert_eq!(s.rows(0), vec![0, 1, 2, 3, 4], "back to the order of rows");
    s.press(0, TablePart::Header(1));
    assert_eq!(s.rows(0), vec![3, 0, 2, 4, 1]);
    // A column that does not sort has no press target.
    assert!(s.part(0, TablePart::Header(2)).is_none());
    assert_eq!(s.shown(0), "5 rows");
}

fn the_sort_prop_sets_the_first_order_and_pages_step() {
    let mut s = Shown::of(SRC);
    let v = s.view(1).expect("table");
    assert_eq!((v.sort, v.page, v.pages), (by("price", true), 0, 3));
    // Largest first: apple 12, Date 9 | Fig 7, Pear 3 | kiwi 1.
    assert_eq!(v.rows, vec![1, 4]);
    assert_eq!(s.shown(1), "1–2 of 5");
    assert!(s.off(1, TablePart::Earlier));
    assert!(!s.off(1, TablePart::Later));
    s.press(1, TablePart::Later);
    assert_eq!(s.rows(1), vec![2, 0]);
    assert_eq!(s.shown(1), "3–4 of 5");
    s.press(1, TablePart::Later);
    assert_eq!(s.rows(1), vec![3]);
    assert!(s.off(1, TablePart::Later), "the last page");
    s.press(1, TablePart::Later);
    assert_eq!(
        s.view(1).expect("table").page,
        2,
        "a press past the end changes nothing"
    );
    s.press(1, TablePart::Earlier);
    assert_eq!(s.rows(1), vec![2, 0]);
    // A new sort goes back to the first page; the column without `sortable` does not sort.
    s.press(1, TablePart::Header(0));
    let v = s.view(1).expect("table");
    assert_eq!((v.sort, v.page, v.rows), (by("name", false), 0, vec![1, 4]));
    assert!(s.part(1, TablePart::Header(1)).is_none());
}

fn a_row_press_runs_on_row_click_with_the_row() {
    let mut s = Shown::of(SRC);
    s.press(1, TablePart::Row(4));
    assert_eq!(s.get(&["local", "picked"]), Value::str("e"));
    assert_eq!(
        s.get(&["local", "at"]),
        Value::Num(4.0),
        "its place in rows"
    );
    s.press(1, TablePart::Later);
    s.press(1, TablePart::Row(0));
    assert_eq!(s.get(&["local", "picked"]), Value::str("a"));
    assert_eq!(s.get(&["local", "clicks"]), Value::Num(2.0));
    // A row on another page is not drawn.
    assert!(s.part(1, TablePart::Row(1)).is_none());
}

fn a_button_in_a_cell_writes_its_row_and_is_no_row_press() {
    let mut s = Shown::of(SRC);
    let (pane, table, button) = (s.pane.clone(), s.node("Table", 1), s.node("Button", 0));
    let eid = s.cx.update(|cx| {
        let p = pane.read(cx);
        let frames = p.runtime().row_frames(table, &Frame::root());
        p.opener_id(button, &frames[4])
    });
    s.window(|window, cx| window.click(eid, cx));
    assert_eq!(s.get(&["shared", "items", "4", "done"]), Value::Bool(true));
    assert_eq!(s.get(&["shared", "items", "1", "done"]), Value::Bool(false));
    assert_eq!(s.get(&["local", "clicks"]), Value::Num(0.0));
    assert_eq!(s.get(&["local", "picked"]), Value::Null);
}

fn an_empty_table_shows_its_text_and_no_pager() {
    let mut s = Shown::of(SRC);
    assert_eq!(s.view(2), None);
    assert_eq!(s.shown(2), "Nothing yet.");
    assert!(s.part(2, TablePart::Later).is_none());
}

fn the_reader_s_sort_and_page_outlast_an_update_of_rows() {
    let mut s = Shown::of(SRC);
    s.press(1, TablePart::Later);
    let pane = s.pane.clone();
    s.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            p.runtime()
                .set(
                    &["shared".into(), "items".into(), "3".into(), "price".into()],
                    Value::Num(100.0),
                )
                .expect("set");
            cx.notify();
        })
    });
    s.frames();
    // kiwi now costs most: kiwi, apple | Date, Fig.
    let v = s.view(1).expect("table");
    assert_eq!((v.page, v.rows), (1, vec![4, 2]));
}

fn the_reader_s_sort_and_page_outlast_rows_that_are_briefly_empty() {
    let mut s = Shown::of(SRC);
    s.press(1, TablePart::Header(0));
    s.press(1, TablePart::Later);
    let v = s.view(1).expect("table");
    assert_eq!((v.sort.clone(), v.page), (by("name", false), 1));
    let items = s.get(&["shared", "items"]);
    let pane = s.pane.clone();
    let set = |s: &mut Shown, v: Value| {
        s.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.runtime()
                    .set(&["shared".into(), "items".into()], v)
                    .expect("set");
                cx.notify();
            })
        });
        s.frames();
    };
    set(&mut s, Value::List(Default::default()));
    assert_eq!(s.view(1), None, "an empty table shows no rows");
    set(&mut s, items);
    // By name: apple, Date | Fig, kiwi | Pear; still the second page.
    let v = s.view(1).expect("table");
    assert_eq!((v.sort, v.page, v.rows), (by("name", false), 1, vec![2, 3]));
}

fn a_table_over_the_list_limit_shows_the_first_rows_and_says_so_once() {
    let limits = Limits {
        max_list: 3,
        ..Limits::default()
    };
    // A list over the limit does not build in the view, so the store holds it already.
    const SRC: &str = r#"<View version="0.1" shared={{ items: [] }}>
  <Table rows={shared.items} sortable columns={["name"]} />
</View>"#;
    let store = MemoryStore::handle();
    let rows = ["Pear", "apple", "Fig", "kiwi", "Date"]
        .iter()
        .map(|n| Value::map([("name".to_string(), Value::str(n))].into()))
        .collect();
    store
        .borrow_mut()
        .set(&["items".to_string()], Value::list(rows));
    let mut s = Shown::with(SRC, limits, store);
    let pane = s.pane.clone();
    // Five items, three shown; the reader's sort orders the three that are kept.
    assert_eq!(s.rows(0), vec![0, 1, 2]);
    s.press(0, TablePart::Header(0));
    assert_eq!(s.rows(0), vec![1, 2, 0]);
    let t = s.node("Table", 0);
    let limit: Vec<_> = s.cx.update(|cx| {
        pane.read(cx)
            .runtime()
            .diagnostics()
            .into_iter()
            .filter(|d| d.code == "limit-list" && d.node == Some(t))
            .collect()
    });
    assert_eq!(limit.len(), 1, "{limit:?}");
}

fn a_text_cell_s_id_follows_its_row_not_its_place() {
    let mut s = Shown::of(SRC);
    let (pane, t) = (s.pane.clone(), s.node("Table", 1));
    let ids = |s: &mut Shown| -> Vec<ui::ElementId> {
        s.cx.update(|cx| {
            pane.update(cx, |p, _| {
                let frames = p.runtime().row_frames(t, &Frame::root());
                frames.iter().map(|f| p.table_text_id(t, f, 0)).collect()
            })
        })
    };
    let before = ids(&mut s);
    let pane2 = s.pane.clone();
    s.cx.update(|cx| {
        pane2.update(cx, |p, cx| {
            let items = p.runtime().get(&["shared".into(), "items".into()]);
            let mut list = items.as_list().expect("list").to_vec();
            list.insert(0, Value::map([("id".to_string(), Value::str("z"))].into()));
            p.runtime()
                .set(&["shared".into(), "items".into()], Value::list(list))
                .expect("set");
            cx.notify();
        })
    });
    s.frames();
    let after = ids(&mut s);
    // Every row keeps its text IDs one place further down; the new row has its own.
    assert_eq!(&after[1..], &before[..]);
    assert!(!before.contains(&after[0]));
}

fn the_reader_s_page_outlasts_rows_that_shrink_for_a_moment() {
    let mut s = Shown::of(SRC);
    s.press(1, TablePart::Later);
    s.press(1, TablePart::Later);
    assert_eq!(s.view(1).expect("table").page, 2);
    let items = s.get(&["shared", "items"]);
    let pane = s.pane.clone();
    let set = |s: &mut Shown, v: Value| {
        s.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.runtime()
                    .set(&["shared".into(), "items".into()], v)
                    .expect("set");
                cx.notify();
            })
        });
        s.frames();
    };
    let two = items.as_list().expect("list")[..2].to_vec();
    set(&mut s, Value::list(two));
    let v = s.view(1).expect("table");
    assert_eq!((v.page, v.pages), (0, 1), "two rows fit on the first page");
    set(&mut s, items);
    let v = s.view(1).expect("table");
    assert_eq!((v.page, v.rows), (2, vec![3]), "the third page again");
    // A press steps from the page shown.
    s.press(1, TablePart::Earlier);
    assert_eq!(s.view(1).expect("table").page, 1);
}

fn a_page_turned_from_a_clamped_page_is_the_one_kept() {
    let mut s = Shown::of(SRC);
    s.press(1, TablePart::Later);
    s.press(1, TablePart::Later);
    let items = s.get(&["shared", "items"]);
    let pane = s.pane.clone();
    let set = |s: &mut Shown, v: Value| {
        s.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.runtime()
                    .set(&["shared".into(), "items".into()], v)
                    .expect("set");
                cx.notify();
            })
        });
        s.frames();
    };
    // Four rows: the third page asked for shows as the second.
    let four = items.as_list().expect("list")[..4].to_vec();
    set(&mut s, Value::list(four));
    assert_eq!(s.view(1).expect("table").page, 1);
    // The reader steps back from the page they see, to the first.
    s.press(1, TablePart::Earlier);
    assert_eq!(s.view(1).expect("table").page, 0);
    // The rows come back: the first page stays, the old third page does not return.
    set(&mut s, items);
    let v = s.view(1).expect("table");
    assert_eq!((v.page, v.pages), (0, 3));
}

fn a_row_s_id_follows_its_key_not_its_place() {
    let mut s = Shown::of(SRC);
    let ids = |s: &mut Shown| -> Vec<ui::ElementId> {
        (0..s.get(&["shared", "items"]).as_list().expect("list").len())
            .map(|i| s.id(1, TablePart::Row(i)))
            .collect()
    };
    let before = ids(&mut s);
    let pane = s.pane.clone();
    s.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            let items = p.runtime().get(&["shared".into(), "items".into()]);
            let mut list = items.as_list().expect("list").to_vec();
            list.insert(0, Value::map([("id".to_string(), Value::str("z"))].into()));
            p.runtime()
                .set(&["shared".into(), "items".into()], Value::list(list))
                .expect("set");
            cx.notify();
        })
    });
    s.frames();
    let after = ids(&mut s);
    assert_eq!(&after[1..], &before[..]);
    assert!(!before.contains(&after[0]));
    // apple, on the first page, now third in rows, is pressed by its ID.
    s.press(1, TablePart::Row(2));
    assert_eq!(s.get(&["local", "picked"]), Value::str("b"));
}

const TESTS: &[(&str, fn())] = &[
    (
        "a_header_press_sorts_up_then_down_then_back",
        a_header_press_sorts_up_then_down_then_back,
    ),
    (
        "the_sort_prop_sets_the_first_order_and_pages_step",
        the_sort_prop_sets_the_first_order_and_pages_step,
    ),
    (
        "a_row_press_runs_on_row_click_with_the_row",
        a_row_press_runs_on_row_click_with_the_row,
    ),
    (
        "a_button_in_a_cell_writes_its_row_and_is_no_row_press",
        a_button_in_a_cell_writes_its_row_and_is_no_row_press,
    ),
    (
        "an_empty_table_shows_its_text_and_no_pager",
        an_empty_table_shows_its_text_and_no_pager,
    ),
    (
        "the_reader_s_sort_and_page_outlast_an_update_of_rows",
        the_reader_s_sort_and_page_outlast_an_update_of_rows,
    ),
    (
        "the_reader_s_sort_and_page_outlast_rows_that_are_briefly_empty",
        the_reader_s_sort_and_page_outlast_rows_that_are_briefly_empty,
    ),
    (
        "a_table_over_the_list_limit_shows_the_first_rows_and_says_so_once",
        a_table_over_the_list_limit_shows_the_first_rows_and_says_so_once,
    ),
    (
        "a_text_cell_s_id_follows_its_row_not_its_place",
        a_text_cell_s_id_follows_its_row_not_its_place,
    ),
    (
        "the_reader_s_page_outlasts_rows_that_shrink_for_a_moment",
        the_reader_s_page_outlasts_rows_that_shrink_for_a_moment,
    ),
    (
        "a_page_turned_from_a_clamped_page_is_the_one_kept",
        a_page_turned_from_a_clamped_page_is_the_one_kept,
    ),
    (
        "a_row_s_id_follows_its_key_not_its_place",
        a_row_s_id_follows_its_key_not_its_place,
    ),
];

/// Runs every test whose name contains the first non-flag argument, like the standard harness.
fn main() {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    let mut failed = Vec::new();
    let mut ran = 0;
    for (name, test) in TESTS {
        if filter.as_deref().is_some_and(|f| !name.contains(f)) {
            continue;
        }
        ran += 1;
        let ok = std::panic::catch_unwind(test).is_ok();
        println!("test {name} ... {}", if ok { "ok" } else { "FAILED" });
        if !ok {
            failed.push(*name);
        }
    }
    let verdict = if failed.is_empty() { "ok" } else { "FAILED" };
    println!(
        "\ntest result: {verdict}. {} passed; {} failed",
        ran - failed.len(),
        failed.len()
    );
    if !failed.is_empty() {
        std::process::exit(1);
    }
}
