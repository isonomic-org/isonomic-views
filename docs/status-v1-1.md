# Status: charts, value formats, layout and the host API

The entries of 8 December 2026 for charts with several series, sparklines and value formats,
layout, and the host API with the demo app and 1.0.0-rc.1, newest first, moved out of
[status.md](status.md) to keep both files under the size limit. Every deviation from the
issues is stated here.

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
