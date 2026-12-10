# Renderer: tables and lists

Part of the [renderer](renderer.md) spec. The props are in the catalog (`Table`, `Column`,
`List`); this page says how the pane draws them.

## Table columns

Without `Column` children, `columns` sets the columns: a field name, or a record `{key, label,
format, align, sortable}`. A column without a `label` is headed by its key. Without `columns`, the
columns are the fields of the first row when it is a record, headed by the field names, with no
format and left-aligned. A record keeps its fields by name, so they come in name order by bytes
(`Zone` before `age`, `b10` before `b2`), not in the order written: `{name: "Ada", age: 36}` gives
the columns `age` and `name`; pass `columns` for another order or other headers. Only the first row
counts: a field that only later rows have is not a column, and when the first row is not a record (a
number, a text, null) there are no columns. The columns follow the first row of `rows`, so a
`filter` or `sortBy` in `rows` that brings another row first can change them; a reader's sort by a
header does not. A row that lacks a column's field draws a blank cell.

## Column formats

A format changes only how a cell is written.

- `percent` takes a fraction: the number times 100, rounded to a whole percent by the rule of
  `percent()` in expressions (the shortest decimal text, a half away from zero, so `0.285` is
  `29%` and `-0.285` is `-29%`), with digits grouped and a percent sign. A number that is not
  finite is `NaN%`, `∞%` or `-∞%`. `0.256` is `26%`, `1.5`
  is `150%`, `12345` is `1,234,500%`, `-0.05` is `-5%`; a value that rounds to zero is `0%`,
  without a minus. A value that is not a number (the text `"25%"`, true) is shown as written,
  and null is blank.
- `date` takes a date value (from `date()`, `addDays()`, `today()`) or a text that starts with
  a `YYYY-MM-DD` day, and writes it as `Mar 1, 2026` with English month names. A time after the
  day (`"2026-03-01T22:30:00Z"`) is dropped and the written day kept, with no move to the
  reader's time zone. A text that is not such a day, a day that does not exist
  (`"2026-02-30"`), a year outside 1 to 9999 and a number are shown as written; null is blank.
- `number` groups digits and keeps two decimals for a fraction; `currency` writes dollars with
  two decimals. Other values are shown as written in both.

In every format, and without one, a value the format does not take is shown as its text: a
true as `true`, a list as its items joined, null as nothing.

## List items

`items` is a list of texts or records `{title, description, badge, icon}`, every field
optional; a text item is the record `{title: text}`, and a number or a true is shown as its
text. Each item is a row: the marker, then the title, the description under it in the muted
style, and the badge as a small tag at the right. The title and description are selectable
text; the marker, the icon and the badge are not. A record with a description and no title
shows the description alone. A badge is drawn when its text is not empty, so null hides it
and `0` shows "0".

The marker is a bullet, or the item's number with `ordered`. A record's `icon`, when it is a
name from the icon list, takes the bullet's place; in an ordered list the number stays and the
icon follows it. Any other `icon` (a name outside the list, a number, null) leaves the marker
as it is. When `items` is written as a constant, the validator reports each text `icon` of an
item record that is not in the icon list as a `bad-value` warning, "items: 'nope' is not a known
icon", with the hint an `Icon name` gets; an empty or computed name is not checked. `items` that is not a list draws as an empty list: the `empty` text, by default
"Nothing here yet." At most the list limit of items is drawn.
