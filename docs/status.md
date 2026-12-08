# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-08 · End-to-end checks of the demo app on every system

- `examples/host-demo/tests/e2e.rs` (cases in `tests/e2e_cases/` by area, driver and
  runner in `tests/e2e_support/`) drives the demo app as a reader does: pointer, hover, right and double click, a text drag and copy, Tab, the focus
  order, Enter and space, stray keys, the wheel, window sizes from 1 by 1 to 1600 by 1000,
  bursts of presses, streamed and edited source, and 500 and 10 000 orders. 23 cases; part
  of `cargo test`, with no wall-clock limits. The runner reads `cargo test`'s arguments
  (filters, `--exact`, `--skip`, `--list`, `--ignored`, `--include-ignored`) and stops on a
  flag it does not know.
- With `HOST_DEMO_E2E_OUT` every step saves a frame and a line in `steps.txt`;
  `qa/e2e/run.sh` runs the release build, turns the frames into one video per case and
  writes `status.md`.
- `.github/workflows/views-qa.yml` runs it nightly and by hand, as one matrix job over the
  listed Linux, macOS and Windows machines and GitHub's Linux and Windows machines; each
  machine's output is a run artifact.
- `.gitattributes` keeps shell scripts LF for bash on Windows.
- This file had grown past its size limit: the entries of 7 December are now in
  status-forms-3.md.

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

## Tables, a palette color, the last pickers (7 December 2026)

Tables a reader sorts and pages with components in cells, `ColorPicker` and `CodeInput`,
and `MonthPicker` and `DatePicker time` are in [status-forms-3.md](status-forms-3.md).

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
