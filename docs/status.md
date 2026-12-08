# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-08 · End-to-end checks of the demo app on every system

- `examples/host-demo/tests/e2e.rs` (with `tests/e2e_support/`) drives the demo app as a
  reader does: pointer, hover, right and double click, a text drag and copy, Tab, the focus
  order, Enter and space, stray keys, the wheel, window sizes from 1 by 1 to 1600 by 1000,
  bursts of presses, streamed and edited source, and 500 and 10 000 orders. 23 cases; part
  of `cargo test`.
- With `HOST_DEMO_E2E_OUT` every step saves a frame and a line in `steps.txt`;
  `qa/e2e/run.sh` runs the release build, turns the frames into one video per case and
  writes `status.md`.
- `.github/workflows/views-qa.yml` runs it nightly and by hand on the listed Linux, macOS
  and Windows machines and on GitHub's Linux and Windows machines;
  `.github/actions/extra-steps` runs an optional step kept elsewhere before and after.
- `.gitattributes` keeps shell scripts LF for bash on Windows.

Deviations:
- Five cases wait on product bugs and are skipped by default, each naming its issue: Tab
  moves no focus (#114), the demo does not scroll (#115), 500 rows miss the draw budget
  (#116), the open value of 10 000 orders shows a dash (#118), and a double press calls
  the host twice (#119). Found on the screenshots, without a scripted check: #117 (Stat
  text breaks mid-word when narrow), #121 (a toast past the window's left edge) and #120
  ("1 problems").
- Checked on Linux arm64 only. The workflow has not run yet: it does not start on pull
  requests.

## 2026-12-08 · Tests for the built surface, line ends, rule checks

Closes gaps before the first integration: features that were built but that no test named,
and a few small fixes those tests found.

- Markup: CR LF and a lone CR read as LF in kept text, literal bodies and quoted values; a
  byte-order mark at byte 0 is skipped. Every corpus view reads the same with CR LF and a
  mark, also when it streams in; NUL bytes and 256 KB of `<` parse.
- Rules 5 and 6 are tests in `xtask/tests`: only `crates/ui` names the library, only
  `style.rs` reads the theme or names icons, no renderer file holds a raw color or size,
  and no corpus view a bracketed class or a hex color. Three raw sizes found by them moved
  into `style.rs` (`key_cap_width`, `skeleton_line`, `slider_value_width`).
- Playground: `diagnostic_lines` (a count, then at most 40 `line:col code message` lines,
  no position for a diagnostic without a span) and `replay_chunks` (whole characters) are
  public functions with tests; the examples, the replay and the small window are tested.
- New tests: every class utility, token list and height word (catalog and renderer); the
  props of every control, the layout props; the schema and the guide; icons and the square
  for an unknown name; `percent` and `date` table cells; `onChange` on `TextField`,
  `TextArea` and `Slider`; props no corpus view uses draw clean.

Deviations:
- The generated guide, schema and icon list stay in `target/generated`: each is over the
  20 KB file limit, so the catalog spec now says so instead of promising files in `docs/`.
- Not built: class hints that name the nearest utility, `Grid cols` outside 1 to 6 as a
  `bad-value`, a dotted `Column key`, playground arguments.

## 2026-12-08 · Ready to embed: host API, demo app, 1.0.0-rc.1

- The surface an app uses is in `docs/integration.md` and re-exported from `views-gpui`.
- `ViewEvent::Acted(effects)` tells the app what every list of actions did: a press, a
  change, a submit, `onLoad`, a timer, a settled request or an answered question.
- `reload_data(name)` asks the host again for data that changed, keeping state;
  `state(path)` and `set_state(path, value)` read and write by dotted path;
  `shared_changed` and `waiting` on the pane.
- `set_appearance` and `appearance` switch light and dark.
- `Edit::new`; `EditError` and `HostError` implement `std::error::Error`; `Effect` is
  `#[non_exhaustive]`; test-only pane accessors are hidden from the documentation.
- `examples/host-demo` embeds a view as an app does; its smoke test runs headless in CI.
- Every crate is at version 1.0.0-rc.1; `CHANGELOG.md` starts here.

Deviations:
- `reload_data` asks again for every name the view reads when given `None`; there is no push
  of a changed value without asking the host.
- No event for a reader's edit to a bound field alone (a `bind` write is not an action); an
  app reads such state with `state` or saves it through its `SharedStore`.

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
