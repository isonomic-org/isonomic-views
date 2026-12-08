# Status: tables, a palette color, a code, a month and a day with a time

The entries of 7 December 2026 (tables a reader sorts and pages, a palette color and a
one-time code, a month and a day with a time of day), newest first, moved out of
[status.md](status.md) to keep both files under the size limit. Every deviation from the
issues is stated here.

## 2026-12-07 · Tables a reader sorts and pages, with components in cells

Parity step 5, FEATURES.md item 70.

- `Table sortable` lets every column sort when its header is pressed: up, then down, then
  back to the order of `rows`. An arrow beside the header shows the sort. A column's own
  `sortable` wins, in a `columns` record or on a `Column`. `sort="-total"` sets the order
  when the table is first shown. Numbers sort by size; dates, and text that starts with a
  `YYYY-MM-DD` day, sort by day (other date text, such as "Nov 2, 2026", sorts as text);
  text ignores case and reads the numbers in it by size ("Item 9" before "Item 10"). Rows with no value in
  the column come last both ways, and rows that tie keep their order.
- `pageSize` shows that many rows and, under them, the range ("6–10 of 42") with buttons
  for the previous and next page, which switch off at the ends. A new sort goes back to the
  first page, and a page past the end after the rows shrink shows the last page.
- `onRowClick` runs when a row is pressed, with the row as `row` and its position in
  `rows` as `index` (`as` and `index` rename them, as on `For`); `event` is the row.
- `Column` children set the columns. A `Column` with children draws them in each of its
  cells with the row in scope, so `<Checkbox bind={row.done} />` writes into the stored
  list. A press on a component in a cell is not a press on the row. `key` names each row,
  so the state of its components, and a text selection in its cells, follows it when rows
  are added or removed; sorting and paging never move it. A blank key counts as none (the
  row goes by its position), and a repeated key is told apart by how often it came before,
  in `For` as well.
- The validator puts `row` and `index` in scope in `Column` cells, in `key` and in
  `onRowClick`, but not in a `Column`'s own props (`key`, `label`, `format`), which are
  read once for the table, allows text in a `Column`, and says that a `Column` outside a
  `Table` belongs inside one (and that `<Col>` is the stack of content).
- The sort and paging rules live in the runtime (`order`, `page`, `Sort`), so they are
  tested without a window; the sort and page a reader picked are kept per table instance
  in the renderer and outlast updates of `rows`, also a moment in which `rows` is empty.
  `rows` is evaluated once a frame; past `max_list` the first rows are shown and the limit
  is reported once.
- Corpus: new view `order-table`, sorted by total, five rows to a page, with a badge and a
  switch in cells.

Deviations:
- Text cells stay selectable, also in a row with `onRowClick`.
- Headers that sort are not selectable text.
- Keyed `For` items now hash the key with how often it came before, so on upgrade every
  keyed `For` instance gets a new ID once and the state of components under it starts over.

## 2026-12-07 · A palette color and a one-time code

Parity step 4, FEATURES.md item 51.

- `ColorPicker`: a row of the library's color swatches. It stores the name of the color
  ("blue", "chart-2"), never a raw color, so the value can go straight to any prop that
  takes a palette color. `colors` picks which palette names it offers and in what order
  (default blue, green, red, yellow, magenta, cyan and gray); a name outside the palette
  is left out at run time, and the validator reports it when the list is written as
  constants (`bad-value`). A value that is not one of the offered names, such as a raw
  color, shows no swatch picked, and a `Form` treats it as empty.
- `CodeInput`: the library's one-time code boxes. It stores the digits typed as text, so
  leading zeros stay; `length` is 1 to 12 (default 6, a part is dropped, the validator
  reports a constant outside that range or one that is no number), `groups` splits the boxes and `masked` hides
  the digits. `onComplete` runs with the code when the last digit is typed. A bound value
  shows its leading digits.
- Both are fields of a `Form`: `required` on either. A code with fewer than `length`
  digits says "Enter all 6 digits.", one with more says "Enter only 6 digits.", and one
  with anything but digits says "Use digits only." A reset puts both back.
- A `DatePicker` value whose time is not a time of day, such as "2027-03-14T25:00", is no
  longer read as that whole day: a `Form` treats it as empty, and the picker shows none.
- The hint for a `TimePicker` limit that is no time names both clocks; a month grid whose
  host day is out of range opens on `min` or `max` instead of the first year.
- Corpus: new views `label-colors` and `sign-in-code`.

Deviations:
- The library's full color picker also takes any color by hex or sliders, so it is not
  used: a view stores palette names only. The swatches have no arrow keys; Tab moves
  between them.
- Neither field shows an invalid ring yet (FEATURES.md 48): the error text under the field
  is shown as on the other fields. The code boxes take no paste.

## 2026-12-07 · A month, and a day with a time of day

Parity step 4, FEATURES.md item 50: the two pickers that were still missing.

- `MonthPicker`: a button shows the month ("March 2027") and opens a grid of the twelve
  months with a button for the year before and one for the year after. It stores text like
  "2027-03", so two months compare with `<` and `>`. `min` and `max` (a month, or a date in
  one) switch off the months outside them and the years with no month left; a picker that
  is not `required` has a button that clears it. The grid opens on the year of the month
  it holds, or else on this year.
- `DatePicker` takes `time`: the calendar stays open after a day is pressed and has a field
  for the time of day. It stores text like "2027-03-14T09:30"; `hours="12"` shows AM and
  PM, and the stored text stays the same. A second press on the day that is picked closes
  the calendar.
- Both are fields of a `Form`. A month before `min` says "Pick March 2026 or later."; a
  day with a time is checked to the minute ("Pick 2027-03-14 09:00 or later."), where a
  limit without a time stands for its whole day.
- `formatTime` reads the text a picker stores, "09:30" or "2027-03-14T09:30", and shows it
  as written, in no time zone. `date("2027-03")` is the first day of that month, so
  `formatDate(local.month, "MMMM yyyy")` shows a month. Before, `date("2027-03")` was null.
- The limits of a `TimePicker` are read as an author writes them: "09:00", "9am",
  "5:30 PM". A `min` or `max` written as a constant that reads as no time is now an error
  of the validator (`bad-value`), as is one on a `MonthPicker` that is no month; before, a
  wrong limit was skipped without a word. A computed limit that reads as nothing is still
  no limit.
- `max` on a `TagInput` is a whole number: the validator reports a constant with a part
  (2.5) or below zero. At run time a part is dropped and a negative number is no limit.
- Corpus: new views `report-schedule` and `billing-month` (shot with the grid open).
- This file had grown to its size limit: the entries of 29 November are now in
  status-parity-3.md and those of 4 December in status-forms-1.md.

Deviations:
- The month picker is built from the library's popover and buttons; the library has no
  month picker of its own. It has no arrow keys for moving between months.
- `time` with `range` picks days only (the library's range edits no times); the validator
  warns when both are written.
- A day with a time is text, not a value of its own kind: `daysBetween` and `addDays` read
  its day and drop the time. There are no functions that add hours or minutes to it.
- `min` and `max` grey out days in the calendar, not times: a time outside them on the
  first or the last day is caught by the `Form`.
- No invalid ring on the `DatePicker` or the `MonthPicker` (FEATURES.md 48 stands).
