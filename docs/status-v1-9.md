# Status: unfinished formulas, cursors, selection, headings, requests and timers (9 December 2026)

Entries of 9 December 2026: unfinished formulas and lambda names, the text cursor and control
looks, selection by clicks and `truncate` with `lines`, heading levels, requests and timers,
newest first, moved out of [status.md](status.md) to keep both files under the size limit.
Every deviation from the issues is stated here.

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

## 2026-12-09 · Timers hidden between frames, timers in document order, timer periods checked

- Fixed: a `Timer` hidden between two frames, by its `If` or `Else` turning or by its row
  leaving a `For` or a `Table`, no longer runs once more in the next frame; it stops there
  and starts afresh when shown again. Before it runs, the tick checks the way down to each due
  timer with this frame's state, working out the rows of each list once per tick until a
  timer's actions write; a row whose item changed runs with the item as it is now, and a
  timer hidden by one that ran before it in the same frame does not run. In a part only the
  renderer hides (a closed `Dialog`, a `Table` row on another page), a timer is still checked
  as it was last named.
- Fixed: timers due in the same frame run their `onTick` in document order, the rows of a
  `For` in the order of its list as it stands and those of a `Table` in the order of `rows`,
  instead of an order made from the row keys.
- Added: a constant `Timer every` that is no number, 0 or below is a `bad-value` warning that
  the timer never runs; one below 0.1 is a `bad-value` warning that it runs every 0.1
  seconds. `every="2"` stays a number, as for every number prop.
- The clock and timers part of the runtime spec moved to `docs/spec/runtime-time.md`.
- Tests: `crates/views-runtime/tests/timer_shown.rs`, `crates/views-catalog/tests/timer_period.rs`.
