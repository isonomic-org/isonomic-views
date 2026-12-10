# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-10 · Grid tracks, heights and Stack stated and tested

- Changed: a `Row`, `Col`, `Card` or `Grid` with `max-h-N` grows with its content to the cap
  and then scrolls with the wheel; it was cut off. A capped box does not shrink in its
  parent, so one inside another keeps its height and hands the wheel on past its end; the
  offset is kept when the view draws again. Tested headless in `tests/scroll.rs`.
- Changed: a `Grid` without `tracks` now runs an `onHover` written on it (the validator
  still calls the prop `unknown-prop` there).
- Added: `ignored-prop` for a `Grid` with `tracks` that also sets `cols` or `min`, or whose
  cell has a span class, unless the literal `tracks` is a `bad-value` (the grid then uses
  `cols` and `min`). The `ignored-prop` description now covers class words.
- Stated in `docs/spec/renderer-layout.md`: `Grid min`, row span, the `tracks` vocabulary
  (1 to 6 words from `1fr` to `6fr`, no pixels or `auto`), `min-h-*`, `max-h-*`, `aspect-*`
  and `Stack` placement and presses. These were built before; their window tests pass.
- Internal: the class mapping moved from `style.rs` to `style/classes.rs` (no theme read
  there), to keep `style.rs` under the size limit.
- Deviation: the layout engine's grid takes only equal columns, so `tracks` is drawn as rows
  of cells that grow by their shares; spans and `min` do not apply there (hence the
  warning), and a `Grid` with `tracks` and `max-h-N` cuts instead of scrolling. A `View`
  with `max-h-N` is not tested.

## 2026-12-10 · Table: filter, rows by keyboard, totals, a header that stays

- Added: `Table filter`, a text (usually bound to a `TextField`'s state): the rows where some
  cell's shown text contains it, ignoring case and the spaces around it. Sort, pages and
  totals apply after it; when nothing matches the `empty` text shows, by default "No rows
  match.". The pane's note counts the kept rows.
- Added: rows by keyboard in a table with `onRowClick`: one Tab stop; Up, Down, Home and End
  move between the kept rows (turning the page, scrolling a capped body), Enter runs
  `onRowClick` with the row as `event`. The current row follows its row's `key` across
  streamed rows, re-sorts and data changes; the row now at its place takes over when it goes.
  The focus ring (the `ring` token, new in `style::Tokens`) shows on it only after keyboard
  input. The table's keys do not reach the view's `onKey`, and Enter with no current row
  does nothing.
- Added: `Column total` (and `total` in a `columns` record): `sum`, `avg`, `min`, `max` or
  `count`, drawn in a last row over the kept rows of every page. Numbers only, NaN skipped, in
  the column's format; no number gives an empty cell; `count` counts cells with a value and is
  a plain whole number. A total is formatted once from the raw numbers and covers the rows kept
  under the list limit, as the drawn rows do.
- Added: `Table height` (`xs` to `xl`): the rows grow to that height and then scroll between a
  header and a totals row that stay. Header and rows share one width in equal column shares,
  so they stay aligned as rows stream in.
- Added: a dotted column key follows a path (`customer.name`); a field of exactly that name
  wins. Sort and filter read it too. `views_runtime` exports `cell`, `cell_text`,
  `filter_text`, `keeps` and `Total` for these rules.
- Stated and tested: rows that are not a list, rows that are not records, missing keys, mixed
  types under a number column, and wide tables with long text, which are cut to one line in
  equal column shares (no wrap, no sideways scroll inside a table). See
  `docs/spec/renderer-tables.md`.
- Deviation: the header does not stick inside an author's `ScrollArea`; the renderer has no
  sticky positioning for a part of a child, so the header stays only with the table's own
  `height`. The current row is not exposed to assistive technology as the active row, and
  Page Up and Page Down are not bound. Window tests in `tests/table_rows.rs` are headless;
  the light and dark screenshots of the ring were not taken on this machine.

## 2026-12-10 · A search field in contained lists, list icons checked, touch through gesture recognition, alt text for refused pictures

- Added: the lists of a `Combobox` and of a multiple `Select` in a contained pane have a
  search field above their options, as the window's own combobox list has. It takes the
  focus when the list opens and starts empty each time; what is typed narrows the options to
  those whose label holds it, in any case and without the spaces around it
  (`contain_search.rs`), and the keys start on the first option left, not on one already
  chosen. Up and Down move along the options left, Enter picks the one the keys are on (a
  choice of several stays open; with no option left it picks nothing, keeps the list open
  and goes no further), Escape closes; Space, Home and End stay in the field. While a search
  is typed the "No choice" row is hidden, and with no option left the `empty` text shows
  under the field. The field has no right-click menu, like every text field in a contained
  pane. Escape or a press on the pane beside the list gives the focus back to the button
  that opened it. Deviation: a multiple `Select` in the window has no search box (the
  library's own list), so only the contained one searches.
- Added: the validator checks the `icon` of each item record in a `List` whose `items` are
  written as a constant, like `items={[{title: "A", icon: "nope"}]}`: an unknown name is a
  `bad-value` warning, "items: 'nope' is not a known icon", with the hint an `Icon name`
  gets. A warning, since the list still draws the item with its usual marker. An empty or
  computed name is not checked there.
- Added: a picture in a `Markdown` body that the host refused (or whose bytes are no
  picture) shows its alt text in muted type, where the picture would be, read out as an
  image with that name. The library's text view has no fallback of its own for a picture
  that fails, so the pane claims such pictures with a Markdown extension of the text view
  and draws the alt text itself; the body is still drawn as written, and nothing is
  fetched. Deviation: a refused picture written as an HTML `<img>` tag still draws nothing.
- Tests: touch through the window's own gesture recognition. Raw finger events go in as the
  platform reports them: a finger that goes down presses nothing until it lifts in place, a
  finger that travels is a scroll and presses nothing, and a finger resting past the long
  press time still taps when it lifts. The long press waits on the test clock, which only a
  test moves (no real timer, no wall clock read in the tests). The recognition itself reads
  the wall clock for the gap between two taps and the speed of a finger, and offers no way
  to give it another clock; each case has one tap at most and a scroll presses nothing at any
  speed, so those readings cannot change what the cases see.
- Tests: `crates/views-gpui/tests/contained_search.rs`, `crates/views-gpui/tests/touch_gestures.rs`,
  `crates/views-catalog/tests/list_icons.rs`, a case in `crates/views-gpui/tests/markdown.rs`.

## 2026-12-10 · Public API made safe to grow

- Changed: every public enum that may gain variants is `#[non_exhaustive]` (values,
  expressions, markup nodes and attribute forms, node kinds, severities, patches, edit and
  host errors, replies, tones, field problems, prop types, categories, utility classes), so
  a match outside its crate needs a `_` arm. Inside the workspace the renderer, the
  playground and the tests have one; an unknown patch makes `Runtime::apply` take the whole
  map, and an unknown markup node or attribute form is reported by the builder as
  `unknown-markup` (new code, a warning) and ignored. Each such arm says it is a deliberate
  fallback.
- Changed: structs a host builds (`Limits` of both crates, `Time`, `Edit`, `FixtureHost`)
  are `#[non_exhaustive]` and made with `Default` or a constructor and `with_*` setters;
  structs a host reads (diagnostics, documents and nodes, `Ask`, `HostImage`, `Request`,
  `SlotRequest`, runs, chart data, catalog entries, `style::Tokens`) are `#[non_exhaustive]`
  with their fields still public. New constructors for tests: `Node::new`, `NodeData::new`,
  `Request::new`, `SlotRequest::new`. Docs, the demo app, the playground and every test use
  them.
- Changed: the pane's hooks for tests and the report (counters, element IDs, `table_view`,
  `field`, `ringed`, `month_year`), the types only they return, `views_gpui::fixtures` and
  `Runtime::evals` are `#[doc(hidden)]`.
- Left exhaustive, closed by nature: `UnOp` and `BinOp` (the language's operators),
  `PropValue` (literal or expression), `Trend` (up, down, flat), `Appearance` (light or
  dark), and the plain records `Span`, `Position`, `Page`, `Sort` and `Inst`. `Chain`,
  `Frame`, `Artifact`, `Runtime` and the stores already have private fields. The renderer
  helpers `views-runtime` exports (formats, keys, chart scales, rules) keep their API.
- README: a "Stability" section. The semantic versioning applies to the git release tags.
- Changed: the minimum Rust version is the pinned toolchain, 1.98, inherited by every crate.
- Spec pages that name the hidden hooks (`hover_id`, `link_look`, `ringed`, `fixtures`) say
  they are test hooks outside the stable API.

## Inline tags, fields, patches and 1.0.0-rc.5 (9 December 2026)

Inline tags in more places, field rings, the text limit, names, segmented controls and
ratings, the runtime taking a change as patches, and 1.0.0-rc.5 are in
[status-v1-12.md](status-v1-12.md).

## Forms, cut frames, crossed bounds and moved cards (9 December 2026)

Form rules and submit, a cut frame that keeps its rows' state, crossed bounds, a disabled
`SegmentedControl`, charts whole at once, comments and moved cards are in
[status-v1-11.md](status-v1-11.md).

## Unfinished formulas and the text cursor (9 December 2026)

Unfinished formulas and lambda names, the text cursor over every text field and the hover and
pressed looks are in [status-v1-10.md](status-v1-10.md).

## Timers, requests, heading levels and click selection (9 December 2026)

Timers hidden between frames, requests that follow the newest of a name, heading levels and
word and block selection by clicks are in [status-v1-9.md](status-v1-9.md).

## Edits that merge state, playground checks, form control names, 1.0.0-rc.4 (9 December 2026)

Edits that merge state at every depth, the playground and tool checks, every form control
named on its own node and 1.0.0-rc.4 are in [status-v1-8.md](status-v1-8.md).

## Popups inside the pane, icon labels and list icons (9 December 2026)

Popups that stay inside the pane, icon and slot labels read out, list icons and table default
columns are in [status-v1-7.md](status-v1-7.md).

## Form controls, layout, menus and Markdown through the host (9 December 2026)

Form control steps and changes, every palette name and class kind in the corpus, view files
on Windows, end-to-end runs, layout containers, menus through branches and Markdown links and
pictures through the host are in [status-v1-6.md](status-v1-6.md).

## The edges of 9 December 2026 and 1.0.0-rc.3

Function and clock edges, state size limits, diagnostics that wait for a streaming node, the
component library from git, formula, state, host, timer, catalog and markup edges and
1.0.0-rc.3 are in [status-v1-5.md](status-v1-5.md).

## The first fixes of 9 December 2026 and 1.0.0-rc.2

No panics in sorting and date arithmetic, markup and edit edge cases, number formats and
rounding, action paths and the text limit, tests of catalog validation, keyed siblings as
fixed points and 1.0.0-rc.2 are in [status-v1-4.md](status-v1-4.md).

## The demo app's end-to-end run, stress tests, request ends (8 December 2026)

The end-to-end checks of the demo app and their fixes, the stress and integration tests,
requests that cancel and time out, the source cut while streaming, negative `slice`
positions, the accordion's border, argument counts and menu items in the schema are in
[status-v1-3.md](status-v1-3.md).

## Formula chains, key presses and tests of the built surface (8 December 2026)

Long formula chains, crossed bounds, streamed props and accessible names, key presses with
hover and focus, and the tests for the built surface are in [status-v1-2.md](status-v1-2.md).

## Charts, value formats, layout and the host API (8 December 2026)

Charts with several series, sparklines, value formats and a progress ring, `Stack` and grid
layout, and the host API with the demo app and 1.0.0-rc.1 are in
[status-v1-1.md](status-v1-1.md).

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
