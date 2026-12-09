# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-09 · Timers hidden between frames, timers in document order, timer periods checked

- Fixed: a `Timer` hidden between two frames, by its `If` or `Else` turning or by its row
  leaving a `For`, no longer runs once more in the next frame; it stops there and starts
  afresh when shown again. Before it runs, the tick checks the way down to each due timer
  with this frame's state; a row whose item changed runs with the item as it is now, and a
  timer hidden by one that ran before it in the same frame does not run. Inside a `Table`
  cell, or in a part only the renderer hides (a closed `Dialog`), a timer is still checked as
  it was last named.
- Fixed: timers due in the same frame run their `onTick` in document order, the rows of a
  `For` in the order of its list as it stands, instead of an order made from the row keys.
- Added: a constant `Timer every` that is no number, 0 or below is a `bad-value` warning that
  the timer never runs; one below 0.1 is a `bad-value` warning that it runs every 0.1
  seconds. `every="2"` stays a number, as for every number prop.
- The clock and timers part of the runtime spec moved to `docs/spec/runtime-time.md`.
- Tests: `crates/views-runtime/tests/timer_shown.rs`, `crates/views-catalog/tests/timer_period.rs`.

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
