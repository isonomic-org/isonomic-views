# Status

What is built, newest first. Every deviation from the issues is stated here.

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
