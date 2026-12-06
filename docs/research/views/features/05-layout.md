# Features: layout (V-053 to V-059)

How children are placed: flex rows and columns, the grid, containers with their own state
(tabs, accordion), scrolling, and the layout features still missing. Renderer:
`views-gpui/src/{render,style,widgets}.rs`; catalog: `components/layout_text.rs`,
`classes.rs`, `tokens.rs`. Spec: `docs/spec/renderer.md` ("Mapping"), `docs/spec/catalog.md`
("Tokens").

| ID | Feature | Mark | Priority |
| --- | --- | --- | --- |
| V-053 | Rows, columns, gap, padding, alignment, wrap | done | P0 |
| V-054 | Grid | partial | P1 |
| V-055 | Cards, tabs, accordion, dividers, spacer | done | P0 |
| V-056 | Scroll area | partial | P1 |
| V-057 | Responsive rules by pane width | missing | P1 |
| V-058 | `Stack`, aspect ratio, min and max height | missing | P1 |
| V-059 | Split panes | missing | P3 |

## V-053 Rows, columns and utilities

- **What**: `Row` (`align` default center, `justify`, `wrap`), `Col` (`align` default
  stretch, `justify`). Classes: `gap-N gap-x-N gap-y-N`, `p-N px-N py-N pt-N pb-N` (N in
  0 1 2 3 4 5 6 8 10 12, times 4 px), `w-full w-N max-w-N h-full h-N` (N in 8 to 128),
  `flex-1 grow shrink-0 min-w-0 wrap`, `items-*`, `justify-*`, text utilities, `bg-muted|
  surface|accent`, `border`, `rounded-*`. Anything else, bracketed values included, is
  `bad-class`. Margin does not exist: gap replaces it.
- **Rules of thumb in the renderer**: fields fill the width of a column and share the width
  of a row; buttons and toggles keep their natural size.
- **Edge cases**: a row whose children are wider than the pane without `wrap` (shrink or
  overflow?); `min-w-0` needed for `truncate` inside a row; `flex-1` children with long
  unbroken text; nested `Col` in `Row` in `Col` to depth 32; `h-full` with no fixed-height
  parent; `pl-N`, `pr-N`, `m-N` (not offered: `bad-class` with a hint); a class listed
  twice with different values (last wins?); `Spacer` in a wrapping row.
- **While streaming**: a row that gains children re-flows; nothing above it moves.

## V-054 Grid (partial)

- **What**: `Grid cols={1..6}` (default 2), equal columns, children fill rows in order;
  `grid-cols-N`, `col-span-N`.
- **Wanted**: auto-fit columns by a minimum width token, row span, unequal tracks from a
  fixed vocabulary (`1fr 2fr`, `auto`), alignment per cell, dense packing.
- **Edge cases**: `col-span` larger than `cols`; `cols={0}`, `cols={7}`, `cols={2.5}`;
  a grid of cards of different heights (rows stretch); a grid in a narrow pane (no responsive
  fallback today: six columns at 200 px wide).

## V-055 Cards, tabs, accordion, dividers, spacer

- **Card**: `title`, `description`, any children. No footer, actions slot or click target.
- **Tabs**: `Tab` children with `label` and `value` (default the label); optional `bind`
  and `onChange`. Without `bind` the selected tab is renderer state per instance.
  - **Interactions**: click a tab; arrow keys move between tabs; Home and End; Tab key moves
    into the panel.
  - **Edge cases**: the bound value matches no tab (first shows?); two tabs with one value;
    a tab added while streaming (selection stays); a tab removed while selected; tabs wider
    than the pane (scroll or wrap); content of hidden tabs is not built (timers inside stop,
    V-079); tab panels of different heights make the page jump.
- **Accordion**: `Section` children with `title` and `open`; `multiple`.
  - **Interactions**: click or Space or Enter on a header toggles; with `multiple` off,
    opening one closes the others.
  - **Edge cases**: `open` on two sections without `multiple`; `open` by expression changing
    after the reader toggled (who wins); a section streaming in while another is open; open
    state is not bindable today.
- **Divider**: horizontal, or `vertical` inside a `Row`. **Spacer**: takes the remaining
  space.
- **Tests**: `views-gpui/tests/cursors.rs`; corpus `faq.view`, `api-explainer.view`.
- **Gaps**: vertical tabs; card footer and actions; bindable accordion state.

## V-056 Scroll area (partial)

- **What**: `ScrollArea height` (xs to xl, default md), vertical only.
- **Interactions**: wheel, trackpad, drag the scrollbar, keyboard (arrows, Page keys, Home,
  End, Space) when focused; scroll chaining to the pane when at an end.
- **Wanted**: horizontal scroll (wide tables, code), `max-h-*` (grow to a cap), sticky
  header, scroll to an item by action, keep the scroll position pinned to the bottom while
  content streams (a log).
- **Edge cases**: a scroll area inside a scroll area; a `Select` popup inside one (not
  clipped); content that shrinks below the height; position kept across streaming and edits
  (keyed by node ID); selection drag that auto-scrolls.

## V-057 Responsive rules (missing)

- **Wanted**: rules by the pane's width, not the window's: `sm:` `md:` `lg:` prefixes on the
  class subset, with breakpoints as tokens; `Grid` columns that drop; `Row` that becomes
  `Col`. A view is shown in a chat column, a side panel and a full window.
- **Edge cases to design for**: a pane dragged across a breakpoint while a field has focus
  (state must stay: same nodes, different style); headless screenshots at fixed widths.

## V-058 Stack, aspect ratio, min and max height (missing)

- **Wanted**: `Stack` overlaps its children with an alignment per child (a badge on an
  avatar's corner, text over an image); `aspect-*` from the same fixed list as `Image ratio`;
  `min-h-*`, `max-h-*` from the size steps.
- **Edge cases to design for**: hit testing in overlapped children (topmost wins); focus
  order in a stack; overflow of an overlay outside the stack's box (clipped).

## V-059 Split panes (missing)

- **Wanted**: `Split` with two or three panes, a draggable divider, sizes in fractions held
  in renderer state or bound, minimum sizes from tokens, keyboard resizing, collapse.

## Not in the checklist

| ID | Feature | Mark | Note |
| --- | --- | --- | --- |
| V-107 | Unknown tag renders a visible placeholder | done | renderer "Mapping" |
| V-108 | Sticky header in scroll areas and tables | missing | parity 4 and 6 |

### V-107 Unknown-tag placeholder

- **What**: a tag that is not in the catalog never blanks the view. The validator reports
  `unknown-component` (an error, with "did you mean `<X>`?" when a catalog name is close)
  and the renderer draws a dashed box with the muted line "`<Tag>` is not available" and
  then the tag's children, laid out as a column. Siblings are unaffected.
- **What it means for the contract**: the result returned to the model has `ok: false`,
  so the model is told; the reader meanwhile sees everything that could be drawn.
- **Edge cases**: an unknown tag inside `Text` (inline position); as a child of a
  component with a fixed child list (`Tabs`, `Table`, `Select`); an unknown tag with
  `bind` or `onClick` (ignored: its props are not checked); a known tag in the wrong case
  (`<button>`, `<TEXT>`); an HTML tag (`<div>`, `<script>`, `<img src>`); a tag that
  exists in a newer catalog version; 500 unknown tags from a loop; a half-streamed name
  (`<Butt` is held back and must never flash a placeholder for `Butt`); the placeholder
  in dark theme and at narrow widths; text selection across it.
- **Source and tests**: `views-gpui/src/display.rs` (the last match arm),
  `views-catalog/src/validate.rs`; `views-gpui/tests/live.rs`
  (`an_unknown_tag_is_a_visible_placeholder`), `views-catalog/tests/catalog.rs`.
- **Gaps**: the placeholder shows to readers what is an authoring error (no host switch
  to hide it); no fallback content the author can give; the children of a `<script>` or
  `<style>` tag are drawn like any others; nothing says which catalog version would know the tag.

### V-108 Sticky header

- **Wanted**: a header that stays at the top while its content scrolls: the header row
  of a `Table`, and a first child of a `ScrollArea` marked to stay.
- **Today**: `ScrollArea` scrolls everything inside a fixed height token; `Table` has no
  scrolling of its own, so a long table either makes the view long or scrolls away with
  its header inside a `ScrollArea`.
- **Edge cases**: a header taller than the scroll area; two sticky children; a sticky
  header and content shorter than the area (no scroll, no shadow); column widths of the
  header and the body when rows stream in (they must stay aligned); horizontal scroll
  (the header moves sideways with the body, stays vertically); keyboard focus moving to
  a row hidden under the header (must scroll into the visible part); text selection that
  starts in the header and ends in a row; a dialog or popover opened from a header cell;
  nested scroll areas.

## Interactions in this group

| Interaction | Trigger | Result | Feature |
| --- | --- | --- | --- |
| Switch tab | click, arrow keys | panel swaps; bound value written; `onChange` runs | V-055 |
| Toggle section | click, Space, Enter on the header | section opens or closes; state per instance | V-055 |
| Scroll | wheel, drag, keys | content moves inside the fixed height | V-056 |
| Resize the pane | host changes width | flex and grid re-flow; no state lost | V-053, V-057 |
