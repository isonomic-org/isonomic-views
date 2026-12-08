# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-08 · Request ends, source cut while streaming

- A request stops waiting without its answer when a list runs `cancel(name)`, when the node
  that started it leaves the view, or when it waited past `set_request_timeout` (host time,
  checked each frame; `request.NAME.error` says it timed out). The host hears each ticket
  through `Host::cancel`; `cancel` and a timeout also give `Effect::Cancelled`, a node
  that left gives no effect.
- The height cap on formula trees (128, from #131) also refuses 16 KB chains of `+`, `.b`,
  `[0]`, `&&` and `??`; a test parses, evaluates and drops them on a 256 KB stack.
- `Artifact::append` keeps at most the source limit; the map still says `limit-source` as a
  build of the whole stream would, and later chunks return no patches. `apply_edits` after a
  cut edits the kept text and keeps the cut; `replace_source` ends it.
- Rows of a `For` whose keys repeat keep their own values and state (they already did) and
  the loop now warns `duplicate-key` once. Inside another loop the warning stays while any
  outer row repeats a key and clears once none does or those rows leave the list.
- `cargo xtask deps` also checks that no test reads the real clock, sleeps or opens a
  socket: files under `tests/` whole, and the `#[cfg(test)]` items of source files.
- `SECURITY.md` says what a view cannot do, what a host must do, and which tests hold each.
- A request that began while the host gave no time counts its timeout from the first frame
  that has one. A request started from a row of a `For` belongs to the template's node: taking
  the row out of the list leaves it waiting (spec and test say so).
- Patches carry node changes only; the append that cuts the source already shows
  `limit-source` in `doc().diagnostics` (tested with a host that mirrors patches).

Deviations:
- The timing checks for these limits are not tests here (rule 8): only the outcome is tested.
- Inline tags inside `Callout` and `Badge` are not built: the alert component takes plain text.

## 2026-12-08 · Long formula chains, crossed bounds, streamed props, accessible names

Fixes #123, #124, #125, #126 and #127.

- Formulas: the parser caps the height of an expression tree at 128 levels (`MAX_HEIGHT`),
  counting every operator of a chain such as `1 + 1 + 1` or `a.b.c`. A longer chain is an
  `expr-syntax` diagnostic ("expression nested too deeply") instead of a stack overflow
  that aborted the process. A tree at the cap evaluates on a 1 MB stack in a debug build.
- `Slider` and `NumberInput`: a bound that is not a finite number is no bound and crossed
  bounds are swapped, so neither panics; a NaN slider value shows the low end and a step
  that is not positive is 1. The validator warns when constant bounds are crossed.
- `Accordion`: the sections marked `open` are read on every frame until the reader presses
  one, so a section that streams in late opens (the `faq`, `photosynthesis-explainer` and
  `release-notes` corpus views now stream to what they show whole).
- `TextField` and `TextArea`: `placeholder` and `rows` follow edits and streaming.
- Accessible names: the `label` of `TextField`, `TextArea`, `NumberInput`, `Slider`,
  `Select`, `TagInput` names the control; `RadioGroup`, `SegmentedControl`, `Rating`,
  `DatePicker`, `CodeInput` and `ColorPicker` sit in a group that carries it.

Deviations:
- Crossed bounds computed at run time are swapped silently; only constant bounds get a
  diagnostic.
- `MonthPicker` keeps its spoken name "label: month", so it also says what it holds.

## 2026-12-08 · Key presses, hover and focus

Parity step 3, last part; FEATURES.md item 82.

- `onKey` and `keys` on the `View`: `onKey` runs when the reader presses a key while the view
  or something in it has the focus, with the key's name as `event`. A name lists the held
  modifiers in the order `ctrl`, `alt`, `shift`, `meta`, then the key, joined by `+`:
  "ctrl+k", "shift+enter", "escape", "?". Letters are lower case, and a capital is `shift`
  with its letter ("A" is "shift+a"). Any other character is named by what Shift makes it
  type, without `shift`, whatever else is held: Shift and `/` is "?", Ctrl, Shift and `/` is
  "ctrl+?", and "shift+/" in `keys` names no key. Alt never changes the name: a press is named by its key
  and modifiers, not by what Option or AltGr makes it type, so Option and `/` is "alt+/"
  though it types `÷`, and Option, Shift and `/` is "alt+?". When the platform gives the key
  unshifted and the typed character says nothing (none, Alt is held, or the key itself with
  Ctrl or Meta), the name uses the character Shift types on that key on the US layout; a
  key the platform gives as `?` with Shift held is "ctrl+?" with Ctrl, and a chord on a key
  that layout does not know keeps `shift`, so Ctrl, Shift and `/` is never "ctrl+/". A key
  that runs nothing draws nothing again. Common spellings are read too ("Esc", "cmd+Enter", "ArrowUp"). With `keys` only
  the keys it lists run `onKey`; without it every key does except one that may type a
  character: no modifier, Shift, Alt (Option), or Ctrl and Alt (AltGr on Windows). A key that
  may type never runs it while a field has the focus (a text, number, tags or code field, or
  a combobox), listed or not, so typing in a field stays typing, with Option and AltGr too.
  A focused button, checkbox or select takes no typing, so `?` there still runs `onKey`. The key still goes on to the control. A press on the view's background gives the view the focus.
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

## Tables, a palette color and days with a time (7 December 2026)

Tables a reader sorts and pages, `ColorPicker` palette colors, `CodeInput`, `MonthPicker`
and days with a time of day are in [status-forms-3.md](status-forms-3.md).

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
