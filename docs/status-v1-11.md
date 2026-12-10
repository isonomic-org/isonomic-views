# Status: 9 December 2026, crossed bounds and moved cards

Entries of 9 December 2026: crossed computed bounds, a disabled `SegmentedControl`, charts
whole at once, comments between expressions and moved cards, newest first, moved out of
[status.md](status.md) to keep both files under the size limit. Every deviation from the issues
is stated here.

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
