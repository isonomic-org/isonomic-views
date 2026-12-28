# Renderer: tables and lists

Part of the [renderer](renderer.md) spec. The props are in the catalog (`Table`, `Column`,
`List`); this page says how the pane draws them.

## Table columns

Without `Column` children, `columns` sets the columns: a field name, or a record `{key, label,
format, align, sortable}`. A column without a `label` is headed by its key. Without `columns`, or
with an empty `columns` (as while it streams in), the
columns are the fields of the first row when it is a record, headed by the field names, with no
format and left-aligned. A record keeps its fields by name, so they come in name order by bytes
(`Zone` before `age`, `b10` before `b2`), not in the order written: `{name: "Ada", age: 36}` gives
the columns `age` and `name`; pass `columns` for another order or other headers. Only the first row
counts: a field that only later rows have is not a column, and when the first row is not a record (a
number, a text, null) there are no columns. The columns follow the first row of `rows`, so a
`filter` or `sortBy` in `rows` that brings another row first can change them; a reader's sort by a
header does not. A row that lacks a column's field draws a blank cell.

A column's `key` names a field. A field of exactly that name wins; otherwise a key with dots
follows the path, so `customer.name` reads `{customer: {name: "Ada"}}` and `items.0.sku` the
first item's `sku`. A path that ends early, as `customer.name` on `{customer: null}`, is a blank
cell. Sorting and the filter read cells the same way.

## Table data at its edges

- `rows` that is not a list (a number, a text, null, a record) is no rows: the table shows its
  empty text. Null says nothing (data still loading); a number, a text or a record is a
  `bad-value` warning on the table, "rows: a record is not a list; nothing is repeated", with a
  hint to use `range(n)`, `keys(r)` or `values(r)`. A literal that is not a list, `rows="x"`, is
  also a `bad-value` from the validator.
- A row that is not a record (a number, a text, null, a list) is drawn as a row of blank
  cells (an em dash in a number, currency or percent column), so the row count stays true; it sorts last in every column and the filter never
  keeps it.
- A row that lacks a column's field, or a path through it, is a blank cell; in a `number`,
  `currency` or `percent` column it is an em dash (—), as null is.
- A cell that holds a record shows its fields as `name: value`, joined by ", "; a list shows
  its items joined by ", "; a number that is none (NaN) is never "NaN": an em dash in a
  number, currency or percent column and a blank cell elsewhere.
- Cells, totals and dates are written in the reader's locale ([locale.md](locale.md)). A
  `currency` column writes money in the ISO 4217 code of its `currency` prop (or field, in
  `columns`), with that currency's decimals; the default is USD.
- Mixed types under a format: the values the format takes are formatted, the rest shown as
  written (see below). A sort puts values of one kind together, numbers before text. A total
  takes only the numbers.
- A table wider than the pane **scrolls sideways**: every column takes an equal share of the
  table's width but never less than 80 pixels (size step 20); when the columns need more than
  the container gives, the header, the rows and the totals scroll sideways together inside the
  table's box (a trackpad swipe, or Shift with the wheel), and the page buttons stay put.
- Very long cell text is **cut**: a cell's text (and a header's) that does not fit its column is
  cut to one line with an ellipsis. Rows keep one line height. Selecting a cut cell copies the
  text as drawn.

## Filter

`filter` is a text, usually bound state (`filter={local.q}` with a `TextField bind={local.q}`).
Without the spaces around it, and when it is not blank, it keeps the rows where some cell
shows text that contains the whole filter, without regard to case. A cell matches by its
shown text, after its format: `1200` under `number` matches `1,2`, not `1200`. Columns that
draw components match by their `key`'s field, when they have a key. A blank filter keeps every
row. The filter comes first: the sort orders the rows it kept, pages count only them ("1–2 of
3"), and the totals are theirs. When nothing matches the table shows its `empty` text, by
default "No rows match." ("No rows." when there are no rows at all). The reader's sort and page
are kept while nothing matches.

## Rows by keyboard

A table with `onRowClick` is one Tab stop. With the focus on it, Up and Down move between the
rows the filter kept, in the order shown; Home and End go to the first and the last. A row on
another page turns the table to that page, and in a table with `height` the row scrolls into
view. Enter runs `onRowClick` for that row, with `row` and `index` in scope and the row as
`event`, as a click does. Keys with Ctrl, Alt, Cmd or Shift are left to the view. A click on a
row also gives the table the focus, and the keys go on from that row. Tab first reaches the
table with the first row on the page as the current row.

The current row is kept by its instance, which follows the row's `key` (its position without
one), so it stays on its row as rows stream in, are re-sorted or change. When it is removed,
the row now at its place in the order takes over (the last row when the list got shorter). The
current row has the focus ring (the `ring` color, drawn inside the row at the ring thickness,
half a spacing step) only while the table has the focus and the last input came from the
keyboard; never after a click. Up, Down, Home, End and Enter are the table's while it has the
focus and rows: they do not reach the view's `onKey`, and Enter with no current row does
nothing. Other keys go on to `onKey`. A table without `onRowClick` takes no focus.

## Totals row

A `Column`'s `total`, or `total` in a `columns` record, is `sum`, `avg`, `min`, `max` or
`count`. A table with at least one draws a last row, after the rows and before the pager, on
the header's surface, each cell aligned as its column. It totals the rows the filter kept, on
every page, not only the page shown. `sum`, `avg`, `min` and `max` take the numbers only
(skipping text, true, null and NaN) and are written in the column's format; with no number
left, or a result that is not a number (infinities that cancel), the cell is empty. `count`
is how many cells hold a value (not null, not blank text), written as a whole number in every
format. Columns without a total have an empty cell. A table with no rows shows its empty text,
with no totals row.

A total is worked out from the raw numbers and then formatted once, so it can differ from the
sum of the rounded cells: `0.333`, `0.333` and `0.333` under `number` show `0.33` each and a
`sum` of `1.00`, not `0.99`. A total covers only the rows the table holds: at most the list limit
(`max_list`, 500 by default) of `rows`, the same first rows that are drawn. The cut is told
once per table by the `limit-list` warning on the table, "only the first 500 rows are
shown", with a hint to page the rows with `pageSize` or show them in a grid the host draws,
through a `Slot`; the reader sees a muted line under the table, "Showing the first 500 of
1,204." The rows past the cut are in neither the rows nor the totals. A list built past the
limit by an expression fails to evaluate; on a table's `rows` that error carries the same hint.

## A header that stays

With `height` (`xs` to `xl`, the `ScrollArea` heights), the table's rows grow to that height
and then scroll inside it, while the header above them and the totals row below them stay in
place. Header and rows are one width and every column an equal share of it, so the header's
columns line up with the rows' as rows stream in. Without `height` the whole table scrolls
with what holds it: a `Table` inside an author's `ScrollArea` scrolls with its header, as the
renderer has no sticky positioning for a part of a child; use `height` on the table instead.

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

The marker is a bullet, or the item's number with `ordered`. Numbers sit right-aligned in a
gutter as wide as the widest number of the list, in digits of one width, so the titles of items
9, 10 and 100 start at one place. A long title wraps under itself, never under the marker. A record's `icon`, when it is a
name from the icon list, takes the bullet's place; in an ordered list the number stays and the
icon follows it. Any other `icon` (a name outside the list, a number, null) leaves the marker
as it is. When `items` is written as a constant, the validator reports each text `icon` of an
item record that is not in the icon list as a `bad-value` warning, "items: 'nope' is not a known
icon", with the hint an `Icon name` gets; an empty or computed name is not checked. `items`
that is not a list draws as an empty list: the `empty` text, by default "Nothing here yet." At
most the list limit of items is drawn, with the same muted line under them as a cut table.
