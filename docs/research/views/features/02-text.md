# Features: text and content (V-017 to V-027)

Everything a reader reads: headings, paragraphs, inline styles, Markdown, lists, code, and the
selection that runs across them. Renderer files: `views-gpui/src/{inline,select,clamp,
display}.rs`; runtime: `Runtime::runs`. Spec: `docs/spec/renderer.md` ("Selecting text",
"Clamped text", "Text with inline tags"), `docs/spec/catalog.md` ("Inline tags").

| ID | Feature | Mark | Priority |
| --- | --- | --- | --- |
| V-017 | Headings, paragraphs, size, weight, tone, alignment | done | P0 |
| V-018 | Inline bold, italic, underline, strike, code, links | done | P0 |
| V-019 | Inline tags inside `Callout`, `Badge`, table cells | missing | P1 |
| V-020 | Markdown | done | P0 |
| V-021 | Lists | partial | P1 |
| V-022 | Quote, figure with caption | missing | P3 |
| V-023 | Code block | partial | P2 |
| V-024 | Math | missing | P2 |
| V-025 | Select and copy text | partial | P0 |
| V-026 | Line clamp, expandable text | done | P0 |
| V-027 | Badge, Kbd | done | P0 |

## V-017 Headings and paragraphs

- **What**: `Heading` levels 1 to 4; `Text` with size, weight, tone and alignment from
  utility classes and props. Text and `{expressions}` mix; whitespace follows the parser's
  rules.
- **Interactions**: select (V-025); none otherwise.
- **Edge cases**: an empty heading; a heading of 16 KB; a level outside 1 to 4; a tone that
  is not one of the six; text with only an expression that is null (draws nothing, takes no
  height?); right-aligned text in a row with a spacer; very long unbroken word; emoji and
  combining marks; mixed scripts on one line.
- **While streaming**: text shows as it arrives; a word cut by a chunk grows without the
  paragraph jumping.

## V-018 Inline styles and links

- **What**: `Strong`, `Em`, `Underline`, `Strike`, `Mono`, `Link` inside `Text`, `Heading`
  and each other, to 16 levels. Drawn as one styled text element, so the sentence wraps as a
  whole. `Link` takes `onClick`, else `Host::open(to)`; a `Link` also stands alone.
- **Interactions**: hover a link (hand, hover look), press (pressed look), release (follow,
  unless text was selected on the way); the hand holds over gaps inside a link.
  `ViewPane::link_look` exposes Rest, Hover, Pressed.
- **Edge cases**: a link that wraps over two lines; two links touching; a link inside
  `Strong` inside `Em`; `Link` in `Link` (`invalid-child`); a style tag directly in a
  container (`misplaced`, hint to wrap in `Text`); an empty `Strong`; an expression that
  becomes empty between two styled runs (gap handling); a link whose `to` is denied by the
  host; press on a link, drag off, release (no follow).
- **Source and tests**: `inline.rs`; `views-runtime/tests/runs.rs`;
  `views-gpui/tests/cursors.rs`.
- **Gaps**: links have no keyboard focus or activation (V-094); no visited state (by design).

## V-019 Inline tags in more places (missing)

- **Wanted**: `Callout`, `Badge`, `Table` cells, `List` items, `Card` titles, `Stat` labels,
  button labels take the same runs. Today they take plain text.
- **Today**: only `Text`, `Heading`, `Link` and the inline tags themselves take inline
  children; `<Strong>` anywhere else is `invalid-child` or `misplaced`. Text in those other
  places comes from a prop (`title`, `label`, `items`) or from plain children.
- **Edge cases**: a link inside a `Callout` (focus order, cursor); a link inside a `Button`
  or a `Link` (must stay an error); inline tags in a prop value (a prop is text, never
  markup); a `Badge` with a long styled run (one line, cut); a table cell with a link in
  every row (500 rows); selection that starts in a `Text` and ends in a `Callout`; clamp
  (V-026) over styled runs.
- **While streaming**: a half-written inline tag inside a `Callout` behaves as inside
  `Text`: the complete runs show and the open tag is closed.

## V-020 Markdown

- **What**: `Markdown` renders its literal body with the library's text view: headings,
  emphasis, lists (nested), quotes, code, links, tables. Selectable; joins the pane's
  selection order.
- **While streaming**: the body is literal text marked not complete; a half-written fence,
  table row or link must not flash raw syntax.
- **Edge cases**: raw HTML in the body (must show as text or drop, never run); an image by
  URL (`url-not-allowed` world: must not load); a link target (goes through `Host::open`?);
  an unclosed fence at the end of the stream; `{braces}` inside the body (literal); a table
  wider than the pane; 16 KB limit.
- **Gaps**: no clamp on `Markdown`; link handling and image policy need a written rule.

## V-021 Lists (partial)

- **What**: `List` draws flat items from `items` (texts, or records `{title, description,
  badge, icon}`), `ordered` or not, with an `empty` text.
- **Wanted**: nesting, items with children and actions, a checklist variant, start number.
- **Edge cases**: an empty list (`empty` text); 500 items; an item that wraps; markers that
  line up for 9, 10, 100.

## V-022 Quote and figure (missing)

- **Wanted**: `Quote` (text, attribution) and `Figure` (any content plus a caption). `Image`
  has `caption` already.
- **Today**: a quote exists only inside `Markdown` (`>` lines); `Quote` and `Figure` are
  `unknown-component` and draw the placeholder (V-107).
- **Edge cases**: a quote in a quote; a quote of several paragraphs; an attribution with a
  link; an empty quote; a `Figure` with no child, with two children, with a `Table` wider
  than the pane, with an `Image` that has its own `caption`; a caption of 300 characters; a
  figure number that must stay stable when another figure streams in above it.

## V-023 Code block (partial)

- **What**: `Code` keeps line breaks, content is literal, the language shows as a label.
- **Wanted**: syntax highlighting from tokens, a copy button (needs V-086), line numbers,
  wrap or horizontal scroll, highlighted lines, a clamp with "show more".
- **Edge cases**: tabs; a 16 KB one-line string; streaming a block (highlight must not
  re-colour settled lines); an unknown language; selection across lines keeps indentation.

## V-024 Math (missing)

- **Wanted**: typeset formulas inline and as a block from a TeX-like subset, drawn with
  tokens (text colour, sizes), selectable as source.

## V-025 Select and copy text (partial)

- **What**: `Text`, `Heading`, inline paragraphs, `Code`, `Stat`, `List`, `Card` titles,
  `Table` cells and `Markdown` register with the window's text selection in paint order. One
  drag runs across blocks; copy gives the text top to bottom with a line break between
  blocks. `select-none` and `select-text` scope it. Labels of controls are not selectable.
- **Interactions**: press and drag; double click (word); triple click (block); shift-click
  to extend; copy shortcut; a drag over text gives the view the focus; the pointer is a text
  cursor over selectable text.
- **Edge cases**: a drag that starts on a button; a drag out of the pane and back; a
  selection that spans a `For` whose list changes; a selection while text streams in below;
  clamped text (copies what is drawn); a selection across a hidden `If`; scroll while
  dragging; copying a table row (no tab between cells yet).
- **Source and tests**: `select.rs`; `views-gpui/tests/select.rs`; corpus
  `selected-text.view` with a `.drag` file.
- **Gaps**: `Callout` text; tab between cells; the selection is lost when a control is
  pressed; select all; keyboard selection; touch handles.

## V-026 Line clamp and expandable text

- **What**: `lines={1..10}` on `Text` and `Heading`; `line-clamp-N` (1 to 6) on any element;
  `truncate` for one line. `expandable` adds a link ("Show more" / "Show less", or `more` /
  `less`) only when the text was actually cut; the open state is per instance.
- **Interactions**: press the link; it shows the hand; state survives streaming and edits.
- **Edge cases**: text that exactly fits N lines (no link); the pane resized so it stops or
  starts being cut; `lines={0}`, `lines={11}`, `lines={2.5}` (no clamp, `bad-value` for
  constants); clamp plus inline links (a link past the cut is not reachable); clamp inside a
  `For`; the last line ending short of the edge (framework cuts by total width).
- **Source and tests**: `clamp.rs`; `views-gpui/tests/{select,cursors}.rs`.
- **Gaps**: a fade instead of an ellipsis; clamping `Markdown`.

## V-027 Badge and Kbd

- **What**: `Badge` with a tone; `Kbd` key caps drawn from tokens (the library's own key cap
  accepts only compile-time keys).
- **Edge cases**: a badge with long text in a narrow row; a badge with an expression that is
  null; `Kbd` with a chord (`Ctrl+K`), platform symbols, a long name ("Backspace").

## Interactions in this group

| Interaction | Trigger | Result | Feature |
| --- | --- | --- | --- |
| Select text | drag, double and triple click, shift-click | highlight in the `selection` token across blocks | V-025 |
| Copy | platform copy shortcut with the view focused | text in reading order, line break between blocks | V-025 |
| Follow a link | press and release on a link without selecting | `onClick`, else `Host::open(to)` | V-018 |
| Hover a link | pointer over | hand, hover look; pressed look while down | V-018 |
| Expand clamped text | press "Show more" | whole text, link reads "Show less" | V-026 |
| Stream text | host appends | paragraph grows in place; nothing above moves | V-017, V-020 |
