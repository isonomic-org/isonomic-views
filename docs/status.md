# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-09 · A cut frame keeps its rows' state and says where it was cut; only `ui` names the library

- Fixed: a frame cut by its budget dropped the state of the loop rows it skipped (in a list
  of 30 text fields, 7 kept theirs), so text typed in a row past the cut was lost. A cut
  frame now keeps the state of the rows it skipped, and drops only that of rows a list it
  reached no longer holds, so a view cut on every frame does not hold the state of rows that
  left; a whole frame drops the state of every row not drawn, as before. Picture and value
  warnings of skipped rows follow the same rule.
- Added: a cut frame gives the writer a `limit` warning on the first node not drawn,
  "drawing took longer than 50 ms, so this node and the rest of the view are hidden" (or
  "the view built more than 10,000 elements, …"), with a hint to draw less at once. It goes
  with the next whole frame.
- Deviation: the time limit stays the 50 ms guard of `Limits::max_render_us`, with the count
  of elements as the budget that cuts the same on every machine; a host that wants 8 ms sets
  `max_render_us: 8_000`, as the tests do.
- Added: `cargo xtask deps` fails when a package other than `ui` names the component library
  or the framework, in code (a crate path, `use`, `extern crate`) or as a dependency in a
  `Cargo.toml`, anywhere in the workspace: sources, tests, examples and the tools. The names
  are read from the dependencies of `crates/ui/Cargo.toml` and what they depend on directly
  in `Cargo.lock`, so the check names no package itself.
- Changed: the frame budget, its clock and its notice moved from `pane.rs` and `render.rs`
  into `crates/views-gpui/src/budget.rs`.
- Tests: `crates/views-gpui/tests/budget_cut.rs` (on a clock the test moves: the drawn texts
  are a prefix, the notice and the warning on the first text not drawn; the next frame whole;
  a fast frame not cut; a cut by the count; 30 rows keep their field state and typed text
  through a cut; on a view cut every frame, rows that leave the list take their state); `xtask/src/names_tests.rs` (paths, aliases, `extern crate`, grouped `use`
  and manifests found; comments, strings and longer names left alone; names read from a
  manifest and lock file; general crates such as `serde` never forbidden; the repository
  passes).
## 2026-12-09 · Text cursor over every text field; hover and pressed looks tested

- Fixed: a `CodeInput` showed the arrow over its boxes, the one text field without the text
  cursor. The row of its boxes now asks for the text cursor while it takes digits; a disabled
  code keeps the arrow.
- Fixed: a link in a sentence was drawn in its rest colour under the pointer and pressed
  wherever the theme's link colour is the text colour (the default theme's): a highlight's
  colour is blended onto the text colour, so the see-through steps vanished and only the
  underline changed. The hover and pressed steps are now the library link's fade laid over
  the background, so they are drawn.
- Tests: `crates/views-gpui/tests/cursors.rs`. A `TextField`, a password field, a `TextArea`,
  the input of a `NumberInput`, a `TagInput` and a `CodeInput` ask for the text cursor, a
  disabled field does not; a press on selectable text starts a selection and one on text in
  or under `select-none` does not (the cursor the text paints is not read in a test); a
  sentence link's hover and pressed colours are opaque steps from the link colour towards the
  background, with a fainter underline at rest.
- Tests: `crates/views-gpui/tests/control_looks.rs` (takes screenshots, so it runs where the
  screenshots do). It compares the window at rest, under the pointer, pressed and after the
  release. A button and a link have a hover and a pressed look; a checkbox, segment, radio,
  tab and the menu and popover buttons a hover look; a disabled button, checkbox and switch
  neither; a link in a sentence is drawn rest, hover and pressed, and at rest again once the
  pointer leaves.
- Partial: the component library draws no hover look on a switch or an accordion header and
  no pressed look on a checkbox, segment, radio or tab (a menu or popover button opens on the
  press). Those looks belong in the library; the test does not assert them.

## 2026-12-09 · Word and block selection by clicks; `truncate` with `lines`

- Tests: `crates/views-gpui/tests/select_clicks.rs`. A double click selects one word (never
  white space, wherever on the line it lands), a triple click the paragraph and nothing of the
  next, a shift-click after a click selects across two paragraphs to the point, and after a
  double click it extends by whole words. The window's selection does all of this already.
- Tests: `truncate` on a long `Text`, or on a `Col` around it, draws one line ending in an
  ellipsis, the same line as `lines={1}`; without either the text wraps.
- Fixed: `truncate` with `lines={3}` drew one line but cut it at the width of three, so the
  ellipsis was out of view and a selection held words not drawn. `truncate`, on the text or on
  any container around it, now cuts after the one line. Opened with `expandable`, such text is
  still one line.


## 2026-12-09 · Heading levels checked and clamped; Markdown honours `select-none`

- Fixed: a `Heading` with a computed `level` below 1 drew at the smallest size; it now draws
  as level 1. Above 4 is level 4, a fraction drops to the level below, and a value that is no
  number (a word, `0 / 0`) is the default level 2. `views_catalog::heading_level` is the one
  rule, used by the renderer.
- Changed: a constant `level` that is not 1, 2, 3 or 4 (`{0}`, `{5}`, `{2.5}`, `"big"`) is
  `bad-value` with the hint "use 1, 2, 3 or 4; 1 is the largest". The generated schema gives
  the literal form of `level` as an integer from 1 to 4.
- Fixed: a `Markdown` body in a `select-none` subtree, or with `select-none` itself, was still
  selected and copied; it is now left out like other text, and `select-text` takes it back.
- Tests: `crates/views-catalog/tests/heading_levels.rs` (accepted and rejected levels, the
  clamp, the schema); `crates/views-gpui/tests/headings.rs` (each level drawn at its own
  height, largest first, no level as level 2, out-of-range levels at the nearest);
  `crates/views-gpui/tests/select.rs` (one drag through a Markdown list and code block in
  reading order; Markdown that opted out is not selected).
- Docs: the renderer's notifications, questions, dialogs, menus and popovers moved from
  `docs/spec/renderer.md` into `docs/spec/renderer-overlays.md`, which keeps the first under
  the file size limit.

## 2026-12-09 · Requests: an answer at once that cannot be stored fails; the scope follows the newest request

- Fixed: an answer at once (`Reply::Now`) that cannot be stored, over a limit on the size of
  state, now fails its request as a later answer does: nothing is stored, `request.NAME.error`
  says why, the rest of the list does not run, the node carries the `limit-state` diagnostic,
  and the effect is `Effect::Host { ok: false, message }` instead of `Effect::Error`.
- Fixed: the `request` scope follows the newest request of each name, of either kind, by its
  ticket. The end of an older request (an answer, a failure, a timeout, its node leaving) no
  longer changes the entry while a newer one has started: an answered `query("save", ...)`
  leaves `request.save.pending` true while a newer `call("save")` waits.
- Changed: a request that starts or ends computes again only the bindings that read its name
  (or the whole scope), and only when its `pending` or `error` changed; before, every binding
  on `request` was computed again.
- The requests part of the runtime spec moved to `docs/spec/runtime-requests.md`.
- Tests: `crates/views-runtime/tests/request_scope.rs`; `state_size.rs` now expects the failed
  request at once.

## Timers, edits, playground checks and 1.0.0-rc.4 (9 December 2026)

Timers hidden between frames and timer periods, edits that merge state at every depth, the
playground and tool checks, every form control named on its own node and 1.0.0-rc.4 are in
[status-v1-8.md](status-v1-8.md).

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
