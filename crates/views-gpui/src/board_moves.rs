// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a move on a `Board` does to its list of cards. Kept apart from the drawing so the
//! rules can be tested without a window: a card keeps its place in the list relative to the
//! cards of its new column, and every other card keeps its own place.

use views_expr::Value;

/// The default field of a card that names its column.
pub(crate) const GROUP: &str = "column";

/// The columns of a board as (key, label): a text is both; a record gives `key` and `label`
/// (the key when it has none). Columns with a blank key are left out.
pub(crate) fn columns(v: &Value) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = vec![];
    for c in v.as_list().unwrap_or(&[]) {
        let (key, label) = match c {
            Value::Map(_) => (c.field("key").to_text(), c.field("label").to_text()),
            other => (other.to_text(), String::new()),
        };
        let key = key.trim().to_string();
        if key.is_empty() || out.iter().any(|(k, _)| *k == key) {
            continue;
        }
        let label = match label.trim().is_empty() {
            true => key.clone(),
            false => label,
        };
        out.push((key, label));
    }
    out
}

/// The name a card is known by across frames: its `id` field, or else its place in the list.
pub(crate) fn card_key(card: &Value, at: usize) -> String {
    let id = card.field("id").to_text();
    match id.trim().is_empty() {
        true => format!("#{at}"),
        false => format!("={id}"),
    }
}

/// Where the card named `key` is in `cards` now, if it is still there.
pub(crate) fn find(cards: &[Value], key: &str) -> Option<usize> {
    match key.strip_prefix('#') {
        Some(at) => at.parse().ok().filter(|&at: &usize| at < cards.len()),
        None => (cards.iter().enumerate()).position(|(i, c)| card_key(c, i) == key),
    }
}

/// The column a card is in: its `group` field, without spaces around it.
pub(crate) fn column_of(card: &Value, group: &str) -> String {
    card.field(group).to_text().trim().to_string()
}

/// The places in `cards` of the cards of column `col`, in order.
pub(crate) fn in_column(cards: &[Value], group: &str, col: &str) -> Vec<usize> {
    (cards.iter().enumerate())
        .filter(|(_, c)| column_of(c, group) == col)
        .map(|(i, _)| i)
        .collect()
}

/// A move done: the new list and what `onMove` gets as `event`.
#[derive(Debug, PartialEq)]
pub(crate) struct Moved {
    pub cards: Vec<Value>,
    pub event: Value,
}

/// Move the card at `from` to column `to`, at place `index` among that column's other cards
/// (clamped to the column). None when nothing would change or `from` is not a card.
pub(crate) fn move_card(
    cards: &[Value],
    group: &str,
    from: usize,
    to: &str,
    index: usize,
) -> Option<Moved> {
    let card = cards.get(from)?;
    let was = column_of(card, group);
    let mut rest: Vec<Value> = cards.to_vec();
    rest.remove(from);
    let others = in_column(&rest, group, to);
    let index = index.min(others.len());
    if was == to && in_column(cards, group, to).iter().position(|&i| i == from) == Some(index) {
        return None;
    }
    // Before the card now at that place in the column, or after the column's last card, or
    // at the end of the list for an empty column.
    let at = match (others.get(index), others.last()) {
        (Some(&i), _) => i,
        (None, Some(&i)) => i + 1,
        (None, None) => rest.len(),
    };
    let moved = card.with_path(&[group], Value::str(to));
    rest.insert(at, moved.clone());
    let event = Value::empty_map()
        .with_path(&["card"], moved)
        .with_path(&["from"], Value::str(was))
        .with_path(&["to"], Value::str(to))
        .with_path(&["index"], Value::Num(index as f64));
    Some(Moved { cards: rest, event })
}

/// A move by the keyboard from the card at `from`: `dx` columns along (-1 or 1, to the end of
/// that column) or `dy` places up or down its own column.
pub(crate) fn step(
    cards: &[Value],
    group: &str,
    cols: &[(String, String)],
    from: usize,
    dx: i64,
    dy: i64,
) -> Option<Moved> {
    let col = column_of(cards.get(from)?, group);
    let ci = cols.iter().position(|(k, _)| *k == col)? as i64;
    if dx != 0 {
        let (to, _) = cols.get(usize::try_from(ci + dx).ok()?)?;
        let end = in_column(cards, group, to).len();
        return move_card(cards, group, from, to, end);
    }
    let pos = in_column(cards, group, &col)
        .iter()
        .position(|&i| i == from)? as i64;
    move_card(cards, group, from, &col, usize::try_from(pos + dy).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(id: &str, col: &str) -> Value {
        Value::empty_map()
            .with_path(&["id"], Value::str(id))
            .with_path(&[GROUP], Value::str(col))
    }

    fn ids(cards: &[Value]) -> Vec<String> {
        cards
            .iter()
            .map(|c| format!("{}:{}", c.field("id").to_text(), c.field(GROUP).to_text()))
            .collect()
    }

    fn board() -> Vec<Value> {
        vec![
            card("a", "todo"),
            card("b", "doing"),
            card("c", "todo"),
            card("d", "done"),
        ]
    }

    #[test]
    fn a_card_moves_to_the_place_asked_in_another_column() {
        let m = move_card(&board(), GROUP, 0, "doing", 0).unwrap();
        assert_eq!(ids(&m.cards), ["a:doing", "b:doing", "c:todo", "d:done"]);
        assert_eq!(m.event.field("from"), Value::str("todo"));
        assert_eq!(m.event.field("to"), Value::str("doing"));
        assert_eq!(m.event.field("index"), Value::Num(0.0));
        let m = move_card(&board(), GROUP, 0, "doing", 9).unwrap();
        assert_eq!(ids(&m.cards), ["b:doing", "a:doing", "c:todo", "d:done"]);
    }

    #[test]
    fn a_card_moved_to_an_empty_column_goes_last() {
        let m = move_card(&board(), GROUP, 1, "later", 0).unwrap();
        assert_eq!(ids(&m.cards), ["a:todo", "c:todo", "d:done", "b:later"]);
    }

    #[test]
    fn a_move_to_where_it_is_does_nothing() {
        assert_eq!(move_card(&board(), GROUP, 2, "todo", 1), None);
        assert!(move_card(&board(), GROUP, 2, "todo", 0).is_some());
        assert_eq!(move_card(&board(), GROUP, 7, "todo", 0), None);
    }

    #[test]
    fn the_keyboard_steps_along_and_within_columns() {
        let cols = columns(&Value::list(vec![
            Value::str("todo"),
            Value::str("doing"),
            Value::str("done"),
        ]));
        let m = step(&board(), GROUP, &cols, 0, 1, 0).unwrap();
        assert_eq!(ids(&m.cards), ["b:doing", "a:doing", "c:todo", "d:done"]);
        let m = step(&board(), GROUP, &cols, 2, 0, -1).unwrap();
        assert_eq!(ids(&m.cards), ["c:todo", "a:todo", "b:doing", "d:done"]);
        assert_eq!(step(&board(), GROUP, &cols, 0, -1, 0), None);
        assert_eq!(step(&board(), GROUP, &cols, 3, 1, 0), None);
        assert_eq!(step(&board(), GROUP, &cols, 0, 0, -1), None);
    }

    #[test]
    fn a_card_is_found_by_its_id_after_the_list_changed() {
        let key = card_key(&board()[2], 2);
        let mut moved = board();
        moved.remove(0);
        assert_eq!(find(&moved, &key), Some(1));
        moved.remove(1);
        assert_eq!(find(&moved, &key), None);
        assert_eq!(find(&moved, "#1"), Some(1));
        assert_eq!(find(&moved, "#5"), None);
    }

    #[test]
    fn columns_take_texts_and_records_once_each() {
        let cols = columns(&Value::list(vec![
            Value::str("todo"),
            Value::empty_map()
                .with_path(&["key"], Value::str("done"))
                .with_path(&["label"], Value::str("Done")),
            Value::str("todo"),
            Value::str(" "),
        ]));
        assert_eq!(
            cols,
            [
                ("todo".to_string(), "todo".to_string()),
                ("done".to_string(), "Done".to_string())
            ]
        );
    }

    #[test]
    fn a_card_s_column_is_matched_without_spaces_around_it() {
        let cards = vec![card("a", " todo "), card("b", "doing")];
        assert_eq!(in_column(&cards, "column", "todo"), [0]);
        let m = move_card(&cards, "column", 0, "doing", 1).expect("a move");
        assert_eq!(m.event.field("from").to_text(), "todo");
    }
}
