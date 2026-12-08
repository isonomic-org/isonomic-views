# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-08 · Key presses, hover and focus

Parity step 3, last part; FEATURES.md item 82.

- `onKey` and `keys` on the `View`: `onKey` runs when the reader presses a key while the view
  or a control in it has the focus, with the key's name as `event`. A name lists the held
  modifiers in the order `ctrl`, `alt`, `shift`, `meta`, then the key, joined by `+`:
  "ctrl+k", "shift+enter", "escape", "?". Letters are lower case, and a capital is `shift`
  with its letter ("A" is "shift+a"). Any other character is named by what Shift makes it
  type, without `shift`, whatever else is held: Shift and `/` is "?", Ctrl, Shift and `/` is
  "ctrl+?", and "shift+/" in `keys` names no key. Alt never changes the name: a press is named by its key
  and modifiers, not by what Option or AltGr makes it type, so Option and `/` is "alt+/"
  though it types `÷`, and Option, Shift and `/` is "alt+?". When the platform gives the key
  unshifted and the typed character says nothing (none, Alt is held, or the key itself with
  Ctrl or Meta), the name uses the character Shift types on that key on the US layout; a
  chord on a key that layout does not know keeps `shift`, so Ctrl, Shift and `/` is never
  "ctrl+/". Common spellings are read too ("Esc", "cmd+Enter", "ArrowUp"). With `keys` only
  the keys it lists run `onKey`; without it every key does except one that may type a
  character: no modifier, Shift, Alt (Option), or Ctrl and Alt (AltGr on Windows). A key that
  may type never runs it while a control in the view has the focus, listed or not, so typing
  in a field stays typing, with Option and AltGr too. The key still goes on to the control. A press on the view's background gives the view the focus.
- `onHover` on `Card`, `Row`, `Col` and `Button`: `event` is true when the pointer comes
  over it and false when it leaves. The pointer passing over is no press, so `onHover`
  follows the `onLoad` rule: `call` and `open` need a `confirm` before them (the validator
  says `bad-action`, the runtime refuses them).
- `onFocus` and `onBlur` on `TextField`, `TextArea` and `NumberInput`, with the field's value
  as `event`. A disabled field runs neither.
- Only text in `keys` names a key: `keys={[1]}` runs on no key, and the validator reports it.
  A list from a formula is not checked: its entries that name no key run on no key.
- A disabled `Button` runs no `onHover`, as a disabled field runs no `onFocus`.
- The validator reports a written key no press is named, such as "alt+÷" (with a hint to
  write the key, "alt+/") or "shift+/", also as one text, `keys={"shift+/"}`. A list from a
  formula is read up to its 32nd entry.
- The validator reports a written key that names no key, a list of more than 32 keys
  (`bad-value`) and `keys` with no `onKey` beside it (`missing-prop`, a warning).
- `ColorPicker`: an empty `colors` list, `colors={[]}`, is reported (`bad-value`): it offers
  nothing to pick. A name that is no palette color is reported once, as before.
- New tests pin a `CodeInput` bound to a number (it is read as its digits, so it has no
  leading zeros), a bound code with a letter in the UI, and day-and-time stamps written with
  a space.

Deviations:
- On Linux the platform reports AltGr with no Alt and gives the character AltGr types as the
  key, so AltGr and `8` on a German layout is "[" there and "ctrl+alt+8" elsewhere.
- `onKey` is on the root only, and it cannot stop a key from reaching the control. There are
  no key events on single controls, and no double click.
- `onHover` is on the four components above only.
- Ctrl and Alt with a character is taken for AltGr, so in a field it is the field's: on
  Linux, where it is no AltGr, such a chord runs `onKey` only out of a field.

## 2026-12-08 · Layout: Stack, responsive prefixes, grid tracks, sideways and capped scroll

Parity step 6 (FEATURES.md 54, 56 to 58), and fixes from the review of the sparklines.

- `Stack` draws its later children over its first, each where its `place-*` class says
  (`top-start` to `bottom-end`, or `center`); the last drawn is on top and takes a press,
  and only the child itself covers what is under it. A stack is as wide as its container,
  or as its first child when that child has a `w-N` class.
- `sm:`, `md:` and `lg:` prefixes (480, 720 and 1024 px, `BREAKPOINTS`) on any class hold
  from that pane width up and win over the bare class. The pane measures its width each
  paint; a drag across a breakpoint keeps every node and its state. `Grid cols` takes a
  record by breakpoint, `{ base: 1, md: 2, lg: 4 }`.
- `Grid min` (a size step) shows as many columns as fit at that least width; `Grid tracks`
  gives the columns shares from `1fr` to `6fr`; `row-span-N` makes a cell taller.
- `ScrollArea direction` scrolls `horizontal` or `both` ways; sideways the content keeps
  its own width and, with no `height`, the area is as tall as its content. With a
  `max-h-N` class and no `height` the area grows to the cap, then scrolls. A first child
  `Sticky` stays in place; a second or later `Sticky` is an `invalid-child`.
- Classes `min-h-N`, `max-h-N` (clips) and `aspect-W/H` (the `Image ratio` list).
- Review fixes: a `sparkline_stroke` token; `progress_text` and `series_color` (a series'
  own color, then `colors`, then `color`) live in the runtime with tests, and the catalog
  states that order; the canvas chart moved from `chart.rs` to `plot.rs`.
- Corpus: new view `trip-board`, checked in light and dark.

Deviations:
- Not built: per-cell grid alignment and dense packing, a sticky `Table` header, a scroll
  area pinned to its end while content streams, scrolling to an item, `Split`, and a `Row`
  that becomes a `Col` at a narrow width.
- A grid with `tracks` places its children row by row and ignores their spans. `Grid min`
  counts the default gap, not a `gap-N` class.
- The first frame of a pane uses the window's width until its own is measured.

## 2026-12-08 · Sparklines, value formats, a progress ring, and null stats and progress

Parity step 5, the rest (sparkline and formats); FEATURES.md items 71 to 73; and fixes from
the review of the charts.

- `Chart type="sparkline"` draws each series as a thin line from its lowest to its highest
  value, with no axes, grid, labels or legend. It is small without a `height`. A `Stat`
  takes a `Chart` as its child and draws it under its numbers; a sparkline also fits a
  table cell.
- `Chart format` and `xFormat` take `number`, `currency`, `percent`, `compact` or `date`,
  the same text as the view's functions of those names (`date` shows a day as "Mar 4" and a
  month as "Mar 2026"). `format` is used for the value under the pointer and for the y
  axis of the charts that draw one; `xFormat` for the x labels and a scatter chart's x
  axis. `colors` lists the series' palette colors in order, or a pie's slices; the
  validator reports a name outside the palette.
- `ProgressRing` is a ring filled to 0 to 100 with what it holds in its middle, a `size`
  of `sm`, `md` or `lg` and a `tone`; `label` names it for assistive technology. A null
  value is an empty ring.
- `Stat`: a null or empty value shows a dash. `delta` takes a number as well as a text: a
  number gets a sign, goes through `deltaFormat` and points up in the success tone or down
  in the danger tone; zero is flat and muted. `deltaTone` overrides the tone. A text delta
  gets the arrow of its sign and keeps its color.
- `Progress`: a null value is still unknown; the bar moves and notes no number, and its
  label shows a dash.
- The rules live in the runtime (`format_value`, `stat_text`, `stat_delta`,
  `progress_value`, `ring_value`) and are tested without a window.
- Review fixes: chart ticks stay finite when the range overflows (values near the largest
  number gave NaN ticks), and the canvas places values by halves for the same reason; the
  pie's radius is a named constant; new tests cover ticks of negative-only and tiny ranges
  and a table page turned while it was clamped.
- `Stat`, `Progress`, `ProgressRing` and `Chart` moved to a catalog file of their own.
- Corpus: new view `store-health`.

Deviations:
- One series of bars, a line or an area still draws with the library's charts, which have
  no y axis: there `format` shows only in the value under the pointer.
- A long stat value is not shrunk to fit its card.

## 2026-12-08 · Charts with several series, stacked, donut, scatter and a legend

Parity step 5, FEATURES.md item 72; and two fixes to the table.

- `Chart y` takes a field, as before, or a list of fields and `{key, label, color}`
  records, one series each. Series colors run through the chart palette unless a record
  names a palette color; `color` still colors a single series. An entry without a key is
  left out, and a value that is no number (numeric text counts) draws as nothing in a line
  or a scatter chart and as zero in bars and areas.
- Several series draw side by side as bars, as lines, or as areas over each other.
  `stacked` stacks bars and areas, values above zero on those above zero and values below
  on those below; it does nothing on other types.
- `type="donut"` is a pie with a hole. `type="scatter"` plots `x` as a number against each
  series, with round ticks on both axes; records whose `x` is no number are left out.
- A legend under the chart names the series. It is on by default with several series;
  `legend` turns it on for one series or for a pie or donut, where it names the slices,
  and `legend={false}` turns it off.
- The numbers (series from `y`, stacked spans, round ticks and their text) live in the
  runtime (`chart_data`, `spans`, `ticks`, `tick_text`) and are tested without a window.
- Table: the page a reader turned to now outlasts `rows` that shrink for a moment, not only
  `rows` that are empty for one; a page button steps from the page shown. A row's element
  ID follows its `key`, so its hover and press state stay with it when rows are added or
  removed.
- Corpus: new view `channel-revenue` with each kind.

Deviations:
- One series of bars, a line or an area still draws with the library's charts and shows its
  value under the pointer; several series, stacked charts and scatter charts draw on a
  canvas from the library's plot parts and show no value under the pointer yet.
- Legend entries are not buttons: a series cannot be hidden from the legend.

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

## Form controls, second part (6 and 7 December 2026)

`Form` with one submit, a reset and rules, select several and the combobox, and time of
day, a range of days and typed tags are in [status-forms-2.md](status-forms-2.md).

## Form controls, first part (4 December 2026)

Radio groups, ratings, field types, help on every control, the cursor audit, `Else`, four
text functions and that day's review fixes are in [status-forms-1.md](status-forms-1.md).

## Parity steps 2 to 4, first parts (29 November 2026)

Pending and error state of requests, `onLoad` and Enter to submit, `today()`, `now()` and
timers, and help text, the required mark and error text on fields are in
[status-parity-3.md](status-parity-3.md).

## Parity step 2 (29 November 2026)

Notify and confirm, `Dialog`, `Popover` and `Menu`, Markdown in the text selection and the
library pin of that day are in [status-parity-2.md](status-parity-2.md).

## Parity step 1 and the takeover (25 to 29 November 2026)

Line clamp, text selection, images, inline text, the gap list, the full icon set, `Slot` and
the takeover entries are in [status-parity-1.md](status-parity-1.md).

## Milestone 1 (14 and 15 November 2026)

The build log of those two days (the shared CI workflow, UI tests on the main thread,
incremental streaming, the move to Isonomic UI) is in
[status-milestone-1.md](status-milestone-1.md).

## Milestone 0 (14 November 2026)

The entries for Milestone 0, with their deviations, are in
[status-milestone-0.md](status-milestone-0.md).
