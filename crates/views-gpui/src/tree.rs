// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Tree`: the library's tree, which draws only the rows in sight and moves, opens and closes
//! from the arrow keys. Its state is held per instance; which items are open is kept by item
//! id, so a change to the items keeps them open.

use std::{
    collections::{HashSet, hash_map::DefaultHasher},
    hash::{Hash, Hasher},
};

use ui::{
    AnyElement, App, AppContext, Context, InteractiveElement, IntoElement, ParentElement, Role,
    SharedString, StatefulInteractiveElement, Styled, TestSupportExt, WeakEntity, Window,
    component::{
        Icon, h_flex,
        list::ListItem,
        tree::{Tree, TreeEvent, TreeItem, TreeState},
    },
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{
    ViewPane,
    navs::field,
    pane::{Held, Slot},
    style,
};

/// What a tree's state was last given: the items (as a hash), the ids of the open items, and
/// each item by id with its place.
pub(crate) struct Made {
    items: u64,
    open: HashSet<String>,
    by_id: Vec<(String, Value)>,
}

/// The id of an item: its `id`, or the labels from the top down to it.
fn item_id(item: &Value, parent: &str) -> String {
    let own = field(item, "id");
    if !own.is_empty() {
        return own;
    }
    let label = field(item, "label");
    if parent.is_empty() {
        label
    } else {
        format!("{parent}/{label}")
    }
}

/// The library's items for a list of records, the visible row count, and every item by id.
fn build(
    items: &[Value],
    parent: &str,
    open: &HashSet<String>,
    depth: usize,
    max: usize,
    out: &mut Vec<(String, Value)>,
) -> (Vec<TreeItem>, usize) {
    let mut rows = 0;
    let mut built = vec![];
    for it in items {
        if out.len() >= max || depth > 64 {
            break;
        }
        let id = item_id(it, parent);
        if out.iter().any(|(i, _)| *i == id) {
            continue;
        }
        out.push((id.clone(), it.clone()));
        let kids = it.field("children");
        let kids = kids.as_list().unwrap_or(&[]);
        let is_open = open.contains(&id);
        let (children, below) = build(kids, &id, open, depth + 1, max, out);
        rows += 1 + if is_open { below } else { 0 };
        let disabled = matches!(it.field("disabled"), Value::Bool(true));
        built.push(
            TreeItem::new(id, field(it, "label"))
                .children(children)
                .expanded(is_open)
                .disabled(disabled),
        );
    }
    (built, rows)
}

fn hash_of(items: &[Value]) -> u64 {
    let mut h = DefaultHasher::new();
    format!("{items:?}").hash(&mut h);
    h.finish()
}

impl ViewPane {
    pub(crate) fn tree_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        let items = self.listed(id, "items", frame);
        let multiple = self.flag(id, "multiple", frame);
        let max = self.rt.limits().max_list;
        if !self.held.contains_key(&key) {
            let open: HashSet<String> = (self.listed(id, "open", frame).iter())
                .map(|v| v.to_text())
                .collect();
            let state = cx.new(|cx| TreeState::new(cx));
            let k = key.clone();
            let sub = cx.subscribe_in(&state, window, move |this, _, ev: &TreeEvent, _, cx| {
                if let Some(Held {
                    slot: Slot::Tree(_, made),
                    ..
                }) = this.held.get_mut(&k)
                {
                    match ev {
                        TreeEvent::Expanded(i) => made.open.insert(i.to_string()),
                        TreeEvent::Collapsed(i) => made.open.remove(&i.to_string()),
                    };
                }
                cx.notify();
            });
            let f = frame.clone();
            // A row the keys moved to is selected as a pressed one is.
            let moved = cx.observe_in(&state, window, move |this, state, _, cx| {
                if this.flag(id, "multiple", &f) {
                    return;
                }
                let Some(now) = state.read(cx).selected_item().map(|i| i.id.to_string()) else {
                    return;
                };
                if this.rt.eval(id, "bind", &f).to_text() != now {
                    this.tree_pick(id, &f, &now, cx);
                }
            });
            let made = Made {
                items: 0,
                open,
                by_id: vec![],
            };
            self.held.insert(
                key.clone(),
                Held {
                    slot: Slot::Tree(state, made),
                    _subs: vec![sub, moved],
                },
            );
        }
        let Some(Held {
            slot: Slot::Tree(state, made),
            ..
        }) = self.held.get_mut(&key)
        else {
            return div().into_any_element();
        };
        let state = state.clone();
        let mut by_id = vec![];
        let (built, rows) = build(&items, "", &made.open, 0, max, &mut by_id);
        let hash = hash_of(&items);
        let changed = made.items != hash;
        made.items = hash;
        made.by_id = by_id.clone();
        let bound = self.rt.eval(id, "bind", frame);
        let chosen: Vec<String> = match &bound {
            Value::List(l) => l.iter().map(|v| v.to_text()).collect(),
            Value::Null => vec![],
            v => vec![v.to_text()],
        };
        state.update(cx, |s, cx| {
            if changed {
                s.set_items(built, cx);
            }
            let want = (!multiple)
                .then(|| chosen.first())
                .flatten()
                .and_then(|c| s.index_of(&SharedString::from(c.clone())));
            if s.selected_index() != want {
                s.set_selected_index(want, cx);
            }
        });
        let words: Vec<String> = by_id.iter().map(|(_, v)| field(v, "label")).collect();
        self.note(id, frame, &words.join("\n"));
        let pane = cx.entity().downgrade();
        let f = frame.clone();
        let chosen_mark = style::tree_chosen();
        let tree = Tree::new(&state, move |ix, entry, _, _, _| {
            let item_id = entry.item().id.to_string();
            let arrow = entry
                .is_folder()
                .then(|| Icon::new(style::tree_arrow(entry.is_expanded())));
            let mut row = ListItem::new(("row", ix)).h(style::tree_row()).child(
                h_flex()
                    .gap_1()
                    .pl(style::tree_indent() * entry.depth() as f32)
                    .child(div().w(style::tree_indent()).children(arrow))
                    .child(div().truncate().child(entry.item().label.clone())),
            );
            if multiple && chosen.contains(&item_id) {
                row = row.suffix(move |_, _| Icon::new(chosen_mark));
            }
            row.on_click(picker(pane.clone(), id, f.clone(), item_id))
        });
        let shown = rows.clamp(1, style::TREE_ROWS) as f32;
        let mut el = div()
            .id(self.eid(id, frame))
            .test_support()
            .role(Role::Group)
            .w_full()
            .h(style::tree_row() * shown)
            .child(tree);
        if let Some(name) = self.name(id, frame) {
            el = el.aria_label(name);
        }
        if items.is_empty() {
            return div().into_any_element();
        }
        el.into_any_element()
    }

    /// A row pressed (or moved to): it is stored and `onSelect` runs with its item.
    fn tree_pick(&mut self, id: NodeId, frame: &Frame, item: &str, cx: &mut Context<Self>) {
        let key = self.key(id, frame);
        let Some(Held {
            slot: Slot::Tree(_, made),
            ..
        }) = self.held.get(&key)
        else {
            return;
        };
        let Some(record) = (made.by_id.iter())
            .find(|(i, _)| i == item)
            .map(|(_, v)| v.clone())
        else {
            return;
        };
        let pick = Value::str(item);
        let v = if self.flag(id, "multiple", frame) {
            let mut now = match self.rt.eval(id, "bind", frame) {
                Value::List(l) => l.to_vec(),
                _ => vec![],
            };
            match now.iter().position(|c| c.to_text() == item) {
                Some(at) => {
                    now.remove(at);
                }
                None => now.push(pick),
            }
            Value::list(now)
        } else {
            pick
        };
        let _ = self.rt.write_bind(id, frame, v);
        self.fire(id, "onSelect", frame, record, cx);
    }
}

fn picker(
    pane: WeakEntity<ViewPane>,
    id: NodeId,
    frame: Frame,
    item: String,
) -> impl Fn(&ui::ClickEvent, &mut Window, &mut App) + 'static {
    move |_, _, cx| {
        let _ = pane.update(cx, |this, cx| this.tree_pick(id, &frame, &item, cx));
    }
}
