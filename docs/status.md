# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-09 · Number formats, rounding, `num`, aggregates with nulls, number props

Fixes #62, #64, #66, #83, #85, #86, #88, #89 and #90.

- `number`, `currency`, `percent` and `round` round by one rule, so they always agree: the
  shortest decimal text of the number, the one Rust's `{}` prints, is rounded a half away
  from zero (`number(2.5)` is `3`, `currency(0.125)` is `$0.13`, `round(1.45, 1)` is 1.5,
  `round(1.005, 2)` is 1.01). `round` of a number too large to
  scale gives the number back instead of infinity.
- `compact` takes the unit of the rounded value (`compact(999999)` is `1M`), and shows
  infinity as `∞` and `-∞`; `currency` keeps the sign of negative infinity (`-$∞`).
  Deviation: `T` is the largest unit, so a value that rounds to 1000T or more stays in
  trillions (`compact(999999999999999)` is `1000T`).
- `num(text)` is null for text not written as digits, including `NaN`, `inf`, `infinity`,
  and for a number too large to hold (`'1e400'`).
- `min`, `max` and `avg` of several values skip a null first value as they skip one
  elsewhere. `merge(5, {a: 1})` names the number, not the record.
- A `Number` prop written as `NaN`, `inf`, `infinity` or `1e400` is `bad-value`; the
  `TagInput` `max`, `CodeInput` `length` and `lines` checks report such a word once, and a
  word in a binding (`max={inf}`) only as an unknown name. The renderer reads such text
  as no value.
- Tests: `crates/views-expr/tests/numbers.rs`, the unit tests of `numbers.rs` and
  `format.rs`, `crates/views-catalog/tests/number_literals.rs`; the ignored `compact` test
  in `stress.rs` runs again.

## 2026-12-09 · Markup and edit edge cases

Fixes #61, #63, #65, #67, #70, #71, #73 and #78.

- `apply_edits` counts overlapping places: `aa` in `aaa` is `Ambiguous { count: 2 }`. The
  count is linear in the source and the find.
- An element that is not closed yet keeps its ID when a sibling of the same tag is added or
  removed before it: an old open node prefers a new node it could have grown into (same
  finished children, text that continues its text, and same props once its opening tag
  was complete) over one that only has its tag, and a new open node is never identical to
  a finished one. While the source only grows the earliest such node still wins, as before.
- `apply` ignores a `Move` of an unknown node, a `Move` to an unknown parent or into the
  moved node itself, and an `Insert` under an unknown parent, so a patch list replayed out of
  step leaves no dangling child or unreachable node.
- `&nbsp;` in text stays U+00A0 and does not collapse; so does a literal no-break space
  (U+00A0, U+2007, U+202F), which used to collapse too.
- A self-closing tag past the nesting limit, or inside a tag that is ignored for it, is
  ignored with `too-deep`, as the same tag with a closing tag is.
- An expression closed by the wrong bracket (`{a)}`, `{max(a, b]}`) is dropped with a
  `wrong-bracket` error, together with a `}` that follows the wrong bracket, and the rest of
  the document is parsed. Brackets are now matched by
  kind, so `{f(a]}` is caught as well. In an attribute, the attribute is dropped.
- An opening tag cut by the end of the input spans its name and complete attributes in the
  tree, and so do its open ancestors, as `Stream::cut` shows it; `Stream::open_end` gives
  that end. `consumed` is unchanged.
- Attributes are de-duplicated with a hash map, so a tag is read in linear time in its
  number of attributes; a unit test counts name comparisons.
- Tests: `crates/views-markup/tests/edges.rs`, `crates/views-ir/tests/edges.rs`, the unit
  tests in `crates/views-markup/src/scan/attr.rs`, and the stress test for overlapping finds,
  no longer ignored.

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
