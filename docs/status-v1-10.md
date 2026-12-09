# Status: 9 December 2026, unfinished formulas and the text cursor

Entries of 9 December 2026: unfinished formulas and lambda names, the text cursor and control
looks, newest first, moved out of [status.md](status.md) to keep both files under the size
limit. Every deviation from the issues is stated here.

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
