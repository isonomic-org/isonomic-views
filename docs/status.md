# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-09 · Fields: rings, the text limit, names, segmented controls and ratings

- A field with an error draws the library's danger ring on `NumberInput`, a one-choice
  `Select` and `DatePicker` (one day, a range, a day and time), as text fields, time
  pickers and tag inputs already did. The library's combobox (a `Combobox`, a `Select` with
  `multiple`) has no invalid look, so the pane draws the same ring around it, and around the
  opener button of a select, combobox or date picker in a contained pane
  (`style::invalid_ring`). `ViewPane::ringed` tells a test which controls the last frame
  ringed. Deviation: the library tells assistive technology nothing of the invalid state,
  and the ring itself is checked through `ringed`, not in pixels (screenshots do not run on
  every machine).
- No field or action stores a text longer than the text limit (16 KB): `write_bind` and the
  storing actions cut every text in the value to its first 16 KB on a character boundary
  (`Runtime::fit_text`, `views_runtime::cut_text`) and leave a `limit-text` warning; a text
  field shows and holds at most the limit, also when state from outside the view is longer,
  and `onChange`, `onSubmit`, `onFocus` and `onBlur` get the cut text. Deviation: a typed
  letter at the limit is dropped without a warning, since nothing new is stored.
- Every control kind has a test that its label is its accessible name, now also each `type`
  of text field, a date range and a date-and-time picker, a field with help and an error,
  and more controls in a contained pane.
- A `SegmentedControl` whose value is none of its options draws no segment chosen, so a
  required one that a form counts as empty looks empty.
- `Rating`: a digit sets that many stars (above `max` sets `max`, 0 clears); the arrows,
  Home and End are the library's. Decided and documented: a press on the current value
  does not clear it but lowers it by one (a press on a lit star sets one below it). A value
  is shown rounded half away from zero within 0 to `max` (3.5 shows 4, -1 shows 0, 99 shows
  `max`) and never written back. Deviation: the hover preview is the library's and is
  checked only for storing nothing; its lit stars are not read by a test.
- Tests: `crates/views-runtime/tests/text_limit.rs`, `crates/views-gpui/tests/field_rings.rs`,
  `crates/views-gpui/tests/rating.rs`, more cases in `crates/views-gpui/tests/names.rs`.

## 2026-12-09 · 1.0.0-rc.5

- Every crate is at 1.0.0-rc.5; `CHANGELOG.md` has its section, with a Breaking entry for
  the failed `Effect::Host` of an answer at once that cannot be stored. The sections for
  1.0.0-rc.4 and 1.0.0-rc.3 moved to `docs/changelog-1.0.0-rc.4.md`.
  `docs/integration.md` pins the tag `v1.0.0-rc.5`.

## 2026-12-09 · Forms: a pattern rule, own words, values as the event, pending submit, shared reset, lines on leave, focus on the first wrong field

- `pattern` on a `TextField` or a `TextArea`: `digits`, `letters`, `alphanumeric`, `slug` or
  `phone`, each a single pass over the text (`views_runtime::pattern_holds`); any other
  name is a `bad-value` in the validator and asks for nothing at run time. Deviation: a
  fixed list only; there is no pattern language.
- `messages` on every field that takes `error`: the author's words for a rule, keyed by the
  prop that sets it (`{required: "Tell us your name."}`); blank words give the standard
  line. `Runtime::field_line` gives the line; the pane shows it.
- `onSubmit` of a `Form` gets the fields' values as `event` (`Runtime::form_values`): each
  value under the last part of its bind path; disabled fields are left out. Deviation: when
  two fields end in the same name (fields of `For` rows among them) the first keeps it;
  there is no `name` prop and no list of rows.
- While a request started by a form's `onSubmit` waits (`Runtime::form_pending`), the form
  takes no submit and its submit buttons are drawn busy and disabled. A request never
  answered keeps it pending until a cancel, the host timeout, a newer request of the name
  or the form leaving the view ends it (`crates/views-runtime/tests/form_pending.rs`).
- `resetShared` on a `Form`: a reset also puts fields bound to shared state back to what
  the view declared. Without it shared state is left alone, as before.
- A text field, text area or number field the reader changed and then left shows its
  broken rule before any submit; a field only visited shows nothing; a reset forgets the
  visits, also of the field that has the focus. Deviation: other controls show theirs
  only after a stopped submit.
- A stopped submit puts the focus in the first field that stops it
  (`Runtime::form_first_problem`). Deviation: only a text field, a text area or a number
  field takes it; other controls leave the focus where it was, and nothing scrolls it
  into view or opens the tab around it.
- Tests: `crates/views-runtime/tests/form_submit.rs`,
  `crates/views-gpui/tests/form_visits.rs`, a pattern case in
  `crates/views-catalog/tests/field_props.rs`.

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

## 2026-12-09 · Crossed bounds told while drawn; a disabled `SegmentedControl`; charts whole at once

- Added: a `NumberInput` or `Slider` whose `min` and `max` are computed and cross, like
  `min={local.lo} max={local.hi}` with `lo` above `hi`, now gives a `bad-value` warning on the
  node, "max: min 10 is above max 1", while the control is drawn: one per loop row, gone once
  the bounds are in order again or the control is hidden. Constant bounds stay the validator's
  warning, told once. The control still swaps the bounds meanwhile, and takes input between
  them; nothing fails.
- Fixed: `SegmentedControl disabled` was drawn and taken as enabled. Every segment is now
  drawn disabled, and presses and keys change nothing and run no `onChange`; the cursor over
  it is the arrow. The focus timer example keeps its length fixed while it runs.
- Charts drawn by the library keep their appear animation off; tests now hold it: a chart
  asks for no next frame after its first, and its first frame is the same picture with motion
  reduced or not.
- Tests: `crates/views-gpui/tests/crossed_bounds.rs` (writing and stepping between crossed
  bounds, the warning once for constants, the warning for computed bounds coming and going);
  `crates/views-gpui/tests/field_limits.rs` (a disabled `SegmentedControl` beside an enabled
  one); `crates/views-gpui/tests/cursors.rs` (the arrow over its segments);
  `crates/views-gpui/tests/chart.rs` (no frame asked for; the first frame the same picture
  with motion reduced or not, a case that captures the window and runs in CI).

## 2026-12-09 · Comments between expressions add no space; moved cards keep their IDs

- Fixed: a comment directly between two expressions or two inline tags read as a space
  (`{1}<!-- c -->{2}` read `1 2`). A comment right after an element or an expression (no
  whitespace between) now joins that node's span, as a comment inside text joins the text,
  so the gap the runtime reads as a space is whitespace only. `{1}<!-- c -->{2}` reads `12`;
  `{1}<!-- c --> {2}` still reads `1 2`. Deviation: the span of such a node covers the
  comment after it. A streamed view sends that wider span as a `set_meta` patch when the
  comment arrives after the node was finished, so streaming ends with the same map as a
  full parse. At the top level, where nothing reads the gaps, a comment joins no span.
- Fixed: identical siblings that moved lost their IDs when matching by place claimed them
  first: two cards swapped across a fixed sibling were rewritten in place, a reversal
  removed and inserted cards, and random orders lost cards. Alignment now matches identical
  finished subtrees right after keys, wherever they moved (as many as possible in order,
  then the rest in order, so twins keep their order), and only then aligns the rest by
  place. Of the in-order sets of identical subtrees, the one that leaves the most of the
  rest in order wins, so a sibling edited into a copy of another keeps its place. Such a card
  keeps its ID and arrives as a move. Streaming and edit stability are
  unchanged (their tests pass as they were). The alignment moved to `build/align.rs`.
- The test of every order of five keyed cards also checks that each key keeps its ID and
  that the moves are as few as the order allows.
- Tests: `crates/views-ir/tests/moves.rs`, `crates/views-runtime/tests/comment_gap.rs`,
  `crates/views-ir/tests/replay.rs`, two streamed sources with comments in
  `crates/views-ir/tests/stream.rs`; the scanner's span check allows comments after an
  expression.

## 2026-12-09 · Unfinished formulas reported once their node is complete; lambda names

- Fixed: the runtime held back an incomplete formula (null, nothing reported) for good, even
  in a node that had finished arriving, so `{local.n +}` in a finished view showed a blank
  with no runtime diagnostic. It now holds one back only while its node is still being
  written; on a complete node it is `expr-syntax`, like the validator says.
- Added: a lambda parameter named `local`, `shared`, `data`, `request` or `event` is
  `shadowed-name` (a warning), as a loop item or index already was. The "did you mean" hint of
  an `unknown-name` now also looks at the lambda parameters and loop names in scope, innermost
  first, and at `event` in an action. The spec states the lookup order.
- Fixed: a formula that does not parse was listed twice by `ViewPane::diagnostics`, once by
  the validator and once by the runtime (since the runtime now reports a formula that stops
  early on a finished node, also in the host demo's status line). The pane lists a runtime
  diagnostic only when the validator has not reported the same code on the same node with the
  same message, the prop name aside; the validator's copy keeps its hint.
- The name checks moved from `validate.rs` to `validate/names.rs`, the runtime's name lookup
  to `runtime/env.rs`, and the pane's accessors for control state to `pane/held.rs`.
- Tests: `crates/views-runtime/tests/unfinished_formula.rs`,
  `crates/views-catalog/tests/lambda_names.rs`, `crates/views-gpui/tests/live.rs`
  (`a_syntax_error_is_listed_once`).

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
