# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-09 · Text cursor over every text field; hover and pressed looks tested

- Fixed: a `CodeInput` showed the arrow over its boxes, the one text field without the text
  cursor. The row of its boxes now asks for the text cursor while it takes digits; a disabled
  code keeps the arrow.
- Tests: `crates/views-gpui/tests/cursors.rs`. A `TextField`, a password field, a `TextArea`,
  the input of a `NumberInput`, a `TagInput` and a `CodeInput` ask for the text cursor, a
  disabled field does not; a press on selectable text starts a selection and one on text in
  or under `select-none` does not (the cursor the text paints is not read in a test); a sentence link's colours are the link token,
  lighter under the pointer and lighter still pressed, of one hue, with a fainter underline
  at rest.
- Tests: `crates/views-gpui/tests/control_looks.rs` (takes screenshots, so it runs where the
  screenshots do). Each pressable control (button, link, checkbox, switch, segment, radio,
  tab, accordion header, menu and popover buttons) is drawn differently under the pointer
  and again while pressed; a disabled button, checkbox and switch are drawn the same; a link
  in a sentence is drawn rest, hover and pressed, and at rest again once the pointer leaves.

## 2026-12-09 · Edits merge state at every depth; row binds follow their key

- Fixed: when the document changes, a field added inside a record the state already holds
  (`form.email` beside a typed `form.name`) gets its starting value, in `local` and in
  `shared` (`MemoryStore::init` merges at every depth too). A value the state holds is kept,
  null included: a field the reader cleared is no longer refilled by the next edit. A field
  whose starting value was null and still holds null takes a new starting value. A changed
  starting value still does not replace what is held.
- Fixed: in a `For` (or `Table`) with a `key`, a write through the item (`bind={row.done}`,
  `set(row.n, 5)`) finds its row by key when it is made, so it lands on the row the reader
  saw after another viewer removed or moved rows, or while the list is sorted under a field
  being typed in, through nested loops too. A row that is gone refuses the write with an
  error and nothing is stored. Without a key, the position is used as before.
- Fixed: the rows of a stored list depend on the list's order and length only, so a write
  inside one row re-evaluates that row's readers and the list, not every row (ticking one row
  of 200 re-evaluates two bindings instead of 401). A write to the list or above it reaches
  every row. Rows of a computed list keep depending on all the list reads. A value cached for
  a keyed row is used only at the position it was computed at, so a row whose key passes to
  another row (a write to `rows.0.id`, rows swapped one write at a time) shows its own values.
- A `bind` to a whole scope (`bind={local}`) is refused by the runtime as by the validator.
- Fixed: a write of the value already held stores nothing, re-evaluates nothing and does not
  raise the store's version. Writing null where nothing was still stores it.
- Fixed: the validator reports `bad-bind` for a bind to a loop index, to the item of a
  computed list (`filter(...)`, `sortBy(...)`, a literal list, a ternary, `data`), to items of
  loops nested inside one, and to a whole scope (`bind={local}`), as the runtime refuses those
  writes; the hint says to loop over the stored list with an `If` inside.
- Added: `shadowed-name`, a warning on a loop whose `as` or `index` is `local`, `shared`,
  `data`, `request` or `event`; inside the loop the name is the loop variable for reads and
  writes alike.
- Changed: the to-do example loops over the stored list with an `If` inside, so its
  checkboxes write when a filter is chosen.
- Tests: views-runtime `edit_merge.rs`, `row_writes.rs` (with a property test of ticks
  through stale frames while the list is shuffled and shrunk), `row_cache.rs` (evaluation
  counts, with a property test over random row writes); views-catalog `bind_roots.rs`, which
  also checks that the validator and the runtime agree on every bind case.

## 2026-12-09 · Playground and tool checks

- The playground takes its clock as a `Clock`: `Clock::system()` (what `Playground::new`
  uses) or `Clock::manual`, a function the playground reads and no timers, so time passes
  only through `Playground::advance`. The sample host's clock is set from it in UTC (offset
  0), every `CLOCK_TICK` (250 ms) on the system clock. A replay is a `Replay`: one chunk of
  `REPLAY_CHUNK` (6) characters per whole `REPLAY_TICK` (16 ms) that passes, the rest of a
  tick carried over. The playground's behaviour is the same as before.
- `Playground` gains `with_clock`, `advance`, `time`, `pane`, `editor_text`,
  `diagnostic_lines` (the list drawn below the view), `replaying`, `open_example`, `load`
  and `start_replay`.
- `cargo xtask report` exits non-zero when a view has an error, draws nothing or streams in
  to other nodes than those parsed at once; its timing targets still only inform. Under CI
  (`CI` set, not `0` or `false`) it reuses the screenshots' debug build instead of a release
  build, so it stays quick, and the required checks now run it.
- `cargo xtask guide` still writes the guide, the schema and the icon list to
  `target/generated` (68 KB, 254 KB and 33 KB, each over the file limit), and now also
  `docs/generated.sha256`, their digests in the format `sha256sum -c` reads. `cargo xtask
  guide --check` and a test of the xtask crate, which the required checks run, fail when
  that file is stale; a CR LF checkout of it still compares equal.
  The schema's keys are written in order, so its text is the same however `serde_json` was
  built.
- Tests: `crates/views-playground/tests/app.rs` (the list below the view, each example
  button, the replay's pace, the clock in UTC across a new year), the xtask tests of the
  digests.

Deviations:
- The generated files are not committed under `docs/`: the schema alone would take 13 files
  under the limit. The catalog spec says so, and the committed digests take their place.

## 2026-12-09 · Every form control named on its own node

- The component library moves to the commit that lets every form control take an accessible
  name. A `TextField`, `TextArea`, `NumberInput`, `Select`, `Combobox`, `Checkbox`, `Switch`,
  `RadioGroup`, `Slider`, `Rating`, `DatePicker`, `TimePicker`, `TagInput` and `CodeInput` now
  carry their `label` on the control's own node, with its role; a `RadioGroup`, `Rating`,
  `DatePicker` and `CodeInput` no longer sit in a named group. A `SegmentedControl` and a
  `ColorPicker` keep the named group around their buttons. In a contained pane the opener
  button of a `Select`, `Combobox` or `DatePicker` carries the name.
- Tests: `crates/views-gpui/tests/names.rs`, one case per control kind, in both popup modes
  where a control has a popup.

## 2026-12-09 · 1.0.0-rc.4

- Every crate is at 1.0.0-rc.4; `CHANGELOG.md` has its section (the sections for 1.0.0-rc.2
  and earlier moved to `docs/changelog-1.0.0-rc.2.md`), and `docs/integration.md` pins the
  tag `v1.0.0-rc.4`.

## 2026-12-09 · Popups that stay inside the pane

- Changed: everything a view opens over other content stays inside its pane by default. The
  new `Host::contain_overlays` defaults to `true`; a host whose view may reach over the window
  returns `false`. The pane reads it once, when it is made. `ViewPane::set_contained(true)`
  contains such a pane too, `false` takes back only that, and `contained()` says which applies.
  `FixtureHost` keeps window-wide popups unless made with `.contained()`.
- A contained pane draws every `Popover`, `Menu`, `Tooltip`, the lists of `Select`, `Combobox`
  and a multiple `Select` (without the search box; a single choice not `required` has a "No
  choice" row), the calendar of a `DatePicker`, the `MonthPicker` grid, `Dialog`, the `confirm`
  question and notifications itself, in a layer over its content, beside the opener, inside the
  pane and clipped to it. Popups opened inside a dialog are drawn above it. A press inside a
  popup closes only those opened from it; a press elsewhere closes them all. When the pane or an
  opener moves, the frame that sees it asks for another, which places the popups again.
- Keys: a list takes the focus, Up, Down, Home and End move, Enter or Space chooses, Escape
  closes the innermost popup; rows are menu items or list options. A dialog or question takes
  the focus and keeps it, closes on Escape, and holds back the view's `onKey`.
- Focus goes back to the popup or dialog a closed popup was opened from; a tall dialog scrolls;
  notifications are announced, take presses and go by themselves after five seconds (the demo
  app's now show in the pane); frames are asked for only while a popup is open.
- A contained `TimePicker` is a typed field with no list; text fields have no right-click menu; a
  finger's long press or double tap selects no text (taps and scrolling still work); a chart shows
  no hover box and lets the wheel through; a tag's remove button has no tooltip. Only the system's
  input method window cannot be contained.
- Tests: views-gpui `contained.rs` (support in `contained_support`) puts a pane smaller than the
  window away from its corner, opens each popup near the pane's edges and checks that no pixel
  outside the pane changes and that the popup is open; it chooses with the keys, closes with
  Escape, keeps a popover open under its list, draws a list over a dialog, places a popup again
  after the pane moves without drawing frames by force, and checks the chart. Two cases show
  that without containment the popover and the text field's menu do reach past the pane.

## 2026-12-09 · Icon and slot labels are read out

- Changed: an `Icon label` is the icon's accessible name: a labelled icon is an image named by
  the label, never drawn and taking no extra space; an icon without one, or with an empty
  label, is decorative and stays out of the accessibility tree. Before, the label was accepted
  and dropped. The catalog now documents it as the name read out, not a visible label.
- Added: an icon name an expression gives that is not in the icon set draws `square` and is a
  `bad-value` warning on the node with the validator's hint (`trash-2` offers `trash-can`); it
  follows the value, a null name has none, and inside a `For` each instance has its own
  (`Runtime::checked_text`). Before, the square was drawn with no word about it.
- Changed: a `Slot label` names the slot: granted or denied, the slot is a group named by the
  label, and a denied slot's notice says what it was for ("Private draft is not available
  here."), keeping "This content is not available here." without a label. Before, nothing
  read the label.
- Spec: `docs/spec/renderer-names.md`.
- Tests: views-catalog `media_labels.rs`, views-runtime `checked.rs`, views-gpui
  `media_labels.rs` (a window test).
## 2026-12-09 · Lists draw their icons; table default columns and formats specified

- Changed: a `List` record's `icon`, when it is a name from the icon list, is drawn in the
  bullet's place; in an `ordered` list the number stays and the icon follows it. Another name
  leaves the bullet. Before, the icon was documented and never drawn.
- Changed: a `List` record with a description and no title shows the description alone,
  without an empty title line before it.
- Added: spec text for a table's default columns (the first row's fields, in name order), the
  `percent` and `date` column formats at their edges, and how a `List` draws its items:
  `docs/spec/renderer-tables.md`.
- Added: corpus view `campaign-results`, a table with default columns, `percent` and `date`
  columns, and a list with icons.
- Tests: `list_items.rs` and `table_formats.rs` in views-gpui.
- Not built: a literal `icon` name in `List` items is not checked by the validator; the list
  draws the bullet for a name outside the icon list.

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
