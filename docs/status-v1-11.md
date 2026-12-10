# Status: 9 December 2026, forms, cut frames, crossed bounds and moved cards

Entries of 9 December 2026: form rules and submit, a cut frame that keeps its rows' state and
only `ui` naming the library, crossed bounds, a disabled `SegmentedControl` and charts, and
comments and moved cards, newest first, moved out of [status.md](status.md) to keep both
files under the size limit. Every deviation from the issues is stated here.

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
