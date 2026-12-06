# Strategy: layout (V-053 to V-059)

References: [../references/05-layout.md](../references/05-layout.md). Tests:
[../qa/05-layout.md](../qa/05-layout.md).

## Order

Step 6 of `docs/parity.md`: responsive utilities, grid tracks, `Stack`, horizontal scroll,
sticky header, aspect ratio. Then split panes with step 11.

## V-053 Rows, columns, utilities

- **Write the overflow rule**: a `Row` without `wrap` shrinks children that can shrink
  (text truncates only with `truncate`, otherwise wraps inside its box) and never draws
  outside the pane; a child with `shrink-0` wider than the pane is clipped at the pane's
  edge. Test it (R-05-01 explains each case).
- **Class conflicts** (R-05-03): the last class in a group wins (`gap-2 gap-4` is `gap-4`;
  `p-2 px-4` gives 16 px sides and 8 px top and bottom). Implement by group in `classes.rs`
  and state it in the guide.
- **Hints for near misses**: `m-*`, `mt-*`, `space-y-*` hint to `gap-*` on the parent;
  `pl-*`, `pr-*` hint to `px-*`. Consider adding `ps-*` and `pe-*` (logical start and end)
  together with right-to-left (V-095) rather than physical left and right.
- **No wrappers**: `If`, `Else` and `For` add no element; keep a test that gap and
  alignment treat their children as the container's own.

## V-054 Grid

- The framework's layout engine already sizes tracks (R-05-06); the work is vocabulary:
  - `cols` keeps 1 to 6; add `min="48"` (a size step): as many equal columns as fit with at
    least that width (auto-fit). This one prop removes most needs for breakpoints.
  - `tracks="1fr 2fr auto"` from a closed grammar: `Nfr` (N 1 to 6), `auto`, a size step.
    No pixel values (rule 6).
  - `row-span-N` (1 to 6) beside `col-span-N`; `align` and `justify` per grid.
- A `col-span` larger than the column count is clamped with a hint, not an error.

## V-055 Cards, tabs, accordion

- `Card`: `<CardFooter>` child and an `action` area (a `Menu` or `Button` in the header);
  `onClick` on a card makes the whole card pressable (hand cursor, hover look, Enter), and
  then controls inside still take their own presses.
- `Tabs`: `orientation="vertical"`; overflow scrolls the tab strip with the active tab kept
  in sight; a bound value that matches no tab selects the first and does not write state;
  `keep` builds hidden panels' state (default off, matching "content of hidden tabs is not
  built").
- `Accordion`: `bind` to a list of open section values (or one value without `multiple`)
  so open state can be driven and saved; the author's `open` is only the starting state
  once the reader has toggled (the reader wins).
- Divider with a label maps to the library's (R-05-23).

## V-056 Scroll area

- `direction="horizontal|both"`; `maxHeight` (grow to a cap) beside `height`; `follow`
  (stay pinned to the end while content grows, released when the reader scrolls up,
  re-pinned at the end; R-05-13); `sticky` on a first child (a header that stays).
- Scroll position is renderer state keyed by node ID, so it survives streaming and edits.
- `scrollTo(key)` action later, with reorder and pages.
- Nested scrolling chains outward only when the inner area is at its end.
- Popups from controls inside are positioned against the window, never clipped (V-063).

## V-057 Responsive rules

- **Container, not window** (R-05-16): breakpoints measure the pane.
- **Grammar**: prefixes `sm:`, `md:`, `lg:` on the existing class subset only, meaning "at
  this pane width and wider"; three width tokens (for example 480, 720 and 1,024 px, defined
  beside the spacing tokens). Unprefixed classes are the narrow layout.
- **Props, too**: `Grid cols={{ base: 1, md: 2, lg: 4 }}` and `Row wrap`. Prefer `Grid min`
  (V-054) in the guide; breakpoints are the escape hatch.
- **Same nodes, different style**: a breakpoint only changes style, so node IDs, focus and
  state are untouched (rule 2). `If when={pane.width > 720}` is deliberately not offered:
  it would swap subtrees and lose state.
- **Where**: `classes.rs` parses prefixes into (breakpoint, class) pairs; the renderer picks
  by the pane's measured width from the previous frame; headless shots take a `--width` list
  so each corpus view is shot narrow and wide.

## V-058 Stack, aspect ratio, min and max height

- `Stack`: children overlap in document order; each child takes `place="top-end"` and so on
  (nine positions) through a class (`place-*`); the stack sizes to its first child. Hit
  testing is topmost first; focus order is document order.
- `aspect-*` classes from the same fixed list as `Image ratio`; `min-h-N`, `max-h-N`,
  `min-w-N` from the size steps.
- A `Badge` on an `Avatar` corner and text over an `Image` are the two corpus views to add.

## V-059 Split panes

- `<Split direction sizes={local.sizes}>` with two or three `Pane min max collapsible`
  children; sizes are fractions; unbound sizes are renderer state; the divider is the
  library's handle (R-05-22) with arrow keys, Home and End (R-05-20); double click resets.
- Below the `sm` breakpoint a `Split` stacks its panes (no divider).

## Risks

- Prefixes multiply the class subset by four; keep the validator table-driven so the guide
  can state the rule in one line rather than listing every combination.
- Reading the pane width from the previous frame can flicker once at a breakpoint; settle
  the width before the first paint in headless mode and allow one extra frame live.
