# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-09 · Action paths, the text limit, strict dates, skeleton lines, class numbers

Fixes #68, #72, #74, #77, #81, #82, #87 and #91.

- Actions: a whole scope (`set(local, 5)`, `toggle(local)`, `append(shared, 1)`) is not a
  path, and a write through a list position that does not exist (`local.items[9]`, a removed
  loop item) or a name on a list (`local.items.name`) stores nothing. Each gives
  `Effect::Error` and an `action` diagnostic instead of replacing the scope or reporting
  `Effect::Set`. `set_state` and two-way binding refuse the same paths. `reset()` with no
  path still restores all local state.
- A loop variable named `local`, `shared` or `data` stands for its item for writes as it does
  for reads (and for what its bindings depend on); over computed items it is not writable.
- An action list that does not parse records an `expr-syntax` diagnostic on the node; it
  goes when the list next runs or a new document fixes or removes it, and a new document
  with another syntax error there names that one.
- A list or record turned into text by a function (`text`, `upper`, `padStart`, `split`,
  `indexOf`, `join`, `+`, ...) is built only up to the text limit, and text a function
  builds past `max_text` and past the longest text it was given is a size error (`upper`
  that grows, long `formatDate` patterns, `plural`, `currency`, `replace` that grows, known
  before it is built). A long host text passed on at its length (`coalesce`, `first`, `max`,
  `trim`, `replace(t, 'a', 'b')`, `t + ''`, `join([t])`, `repeat(t, 1)`) is not refused.
- `date(text)` reads exactly `YYYY-MM-DD`: no sign, no short parts, no further digit after
  the day. A time after the day is still ignored.
- The 1 to 10 `lines` range applies to `Text` and `Heading` only; `<Skeleton lines="12">`
  validates (the renderer draws 1 to 12).
- Class numbers are plain tokens: `gap-+3`, `p-03`, `w-008` are `bad-class`.
- Tests: `crates/views-runtime/tests/write_paths.rs`,
  `crates/views-expr/tests/text_limit_dates.rs`, `crates/views-catalog/tests/lines_numbers.rs`
  and the unit test in `crates/views-expr/src/bounded.rs`.

## 2026-12-09 · No panics in sorting and date arithmetic

Fixes #60, #69, #76 and #79.

- `sortBy` uses an order that is total on any keys: numbers, text, dates, true/false, then
  other values, each kind in its own order, with null and NaN keys last either way. Before,
  keys that could not be compared counted as equal, which is no consistent order, and the
  sort panicked on lists of about 21 items or more, in release builds too.
- Dates a formula makes stay between 0001-01-01 and 9999-12-31: `date(y, m, d)`, `addDays`,
  `addMonths`, `date + n`, `date - n` and `today()` give null outside that range and for NaN
  or infinite counts. `daysBetween`, `date - date` and `weekday` work in floating point or
  reduce first, so no date a host passes in can overflow them either. Before, huge numbers
  panicked in a debug build and wrapped to a wrong date in a release build.
- Tests: `crates/views-expr/tests/no_panics.rs` and the unit tests of `date.rs`.

## 2026-12-08 · Argument counts, the sum of nothing, menu items in the schema, long names

Fixes #93, #95, #96 and #97.

- Formulas: the argument count of every standard function is checked before its values, so
  `abs(null, 1, 2)` or `keys(null, 1)` is a `Function` error while the data is missing, as it
  is once the data arrives. `date` takes one or three arguments; `date(2026, 1)` is an error
  ("date() takes 1 or 3 arguments, got 2"), not null.
- `sum` of an empty or missing list is plain zero, not negative zero, so `text({total:
  sum([])})` writes `0.0` like the literal `0`.
- JSON Schema: the children of `If`, `Else` and `For` are a new `branch` definition, the
  `child` definition plus `MenuItem`, so a menu item inside a branch or loop of a `Menu`, which
  the validator accepts, is valid against the schema.
- Validator hints: a candidate whose length differs from the written name by more than the
  allowed distance is skipped before the edit distance is computed, and the name is lowercased
  once. A 10,000 byte wrong icon name is ruled out by length before any edit distance is worked
  out; no hint changes.

Deviations:
- The schema allows a `MenuItem` in an `If`, `Else` or `For` anywhere, not only inside a
  `Menu`; the validator still reports one outside a menu as `misplaced`.

## 2026-12-08 · Negative positions in slice, the accordion's border

Fixes #128 and #129.

- `slice(list_or_text, start, end?)` counts a negative position from the end:
  `slice([1, 2, 3], -1)` is `3`, `slice([1, 2, 3], 1, -1)` is `2` and
  `slice("abc", -2)` is `bc`. Positions past either end are clamped and a fraction is cut
  toward zero; NaN counts as 0 and an infinite position is clamped. Before, a negative position
  counted as 0. The stress case for #128 runs by default now.
- `Accordion`: the renderer draws its box as it draws a `Card`'s, a rounded border in the
  border color painted over the sections on the accordion's surface, so the four corners are
  whole in light and dark (`style::accordion_box`, tested in `tests/tokens.rs`). Before, the
  corner arcs were missing and the edges stopped short.

## 2026-12-08 · Request ends, source cut while streaming

- A request stops waiting without its answer when a list runs `cancel(name)`, when the node
  that started it leaves the view, or when it waited past `set_request_timeout` (host time,
  checked each frame; `request.NAME.error` says it timed out). The host hears each ticket
  through `Host::cancel`, as it does for a request that a newer one of the same name
  replaced; `cancel` and a timeout also give `Effect::Cancelled`, a node that left gives no
  effect.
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
- A run of an action list clears the `action` warning its last run left (a failure, a
  refused call or a timeout); a failure in the new run puts it back.
- Patches carry node changes only; the append that cuts the source already shows
  `limit-source` in `doc().diagnostics` (tested with a host that mirrors patches).

Deviations:
- The timing checks for these limits are not tests here (rule 8): only the outcome is tested.
- Inline tags inside `Callout` and `Badge` are not built: the alert component takes plain text.

## 2026-12-08 · Stress and integration tests

Tests only; no product code changes. None of these tests reads real time: cost is checked
as counts (evaluator steps, evaluations per click or batch, full reparses, held component
state), and every pane they open, the demo app's included, times its frames on a stopped or
pretend clock.

- `stress.rs` in views-ir, views-expr and views-runtime: sources at the size limit, nesting far
  past the depth limit, hostile bytes and token soup, hostile function arguments, a 2,000-edit
  session, 10,000 clicks, lists at their limit, 100 viewers of one store, and answers that
  come late, twice or never.
- `views-gpui/tests/stress.rs`: every corpus view streamed in small chunks with a frame after
  each, compared with the same view given whole; rapid source replacement; 40 windows; typed
  text across streaming and edits; 300 clicks with resizes across breakpoints; rows that come
  and go; Tab, Shift-Tab, Space and Enter on fields, a checkbox and a button.
- `examples/host-demo/tests/integration.rs`: every order approved in turn, a call the app
  refuses, 800 orders, 120 rounds of new orders and approvals, the view streamed with the
  app's host, and two apps side by side.

The cases for #123 to #127 (long operator chains, crossed slider bounds, a streamed
accordion, placeholders, accessible names) run by default; every corpus view streams,
`faq`, `photosynthesis-explainer` and `release-notes` included. `MonthPicker`'s name is its
label and the month it holds. Cases that show an open issue are ignored and name it
(`--ignored` runs them): #128 (`slice` and negative positions), #61 and #86. The
screenshots show #129: an accordion's border is drawn without its corners.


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

Deviations:
- Five cases waited on product bugs, each naming its issue; all five were fixed in #132 and
  the cases run by default now: Tab
  moves no focus (#114), the demo does not scroll (#115), 500 rows miss the draw budget
  (#116), the open value of 10 000 orders shows a dash (#118), and a double press calls
  the host twice (#119). Found on the screenshots, without a scripted check: #117 (Stat
  text breaks mid-word when narrow), #121 (a toast past the window's left edge) and #120
  ("1 problems").
- Checked on Linux arm64 only. The workflow has not run yet: it does not start on pull
  requests.


## 2026-12-08 · Fixes from the end-to-end run of the demo app

Issues #114 to #121.

- #114, Tab: the window's Tab binding sits on its root, so with nothing focused no Tab reached
  it. The demo app keeps a focus handle on its root and focuses it while nothing has the
  focus; `docs/integration.md` tells a host to do the same. The engine does not take the
  focus by itself, since a pane that grabbed it would get keys meant for the app.
- #115, scrolling: the pane scrolls vertically when the view is taller than it.
- #116, a 500-row list cut by the draw budget: the budget is now a count of elements
  (`Limits::max_render_elements`, 10,000), the same on every machine, and the time limit
  is a 50 ms guard. The rows are still all built each frame; building only the rows in
  sight would drop the state of rows out of sight, so it is not done here.
- #117, Stat text in a narrow window: a value stays on one line with an ellipsis; the demo's
  stat row wraps and its cards grow to share each line.
- #118, 10,000 orders: the step limit is 100,000, so the total is worked out; a cut list says
  "Showing the first 500 of 10,000." under its items; a `Stat` whose value failed says
  "Could not be worked out".
- #119, a double press: a second click on the same button before the next frame is dropped;
  a press from the host always runs.
  The demo's Approve is also disabled for an order already in `shared.approved`, which
  covers a frame drawn before the app's reload has landed.
- #120: "1 problem".
- #121, toasts in a narrow window: a notification is no wider than the window between its
  margins, also when the window narrows while it is up. The library has one notification
  width per app, so with several windows it fits the narrowest. It still covers the top of
  the view, as a toast does.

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
