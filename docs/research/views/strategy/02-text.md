# Strategy: text and content (V-017 to V-027)

References: [../references/02-text.md](../references/02-text.md). Tests:
[../qa/02-text.md](../qa/02-text.md).

## Order

1. Inline runs everywhere text is drawn (V-019), which also closes the selection gap in
   `Callout`.
2. Selection gaps: tab between cells, selection kept on a press, select all (V-025).
3. `Markdown` policy: links, images, streaming of half-written constructs (V-020).
4. `Code`: highlighting and a copy button from the library (V-023).
5. Lists with nesting and children (V-021); `Quote`, `Figure` (V-022).
6. Math (V-024).

## One text path

Text is drawn in several ways today: plain strings, `Runtime::runs` in `inline.rs`,
`Selectable` in `select.rs`, the library's text view for `Markdown`, and plain labels in
components (`Callout`, `Badge`, table cells, list items, card titles, stat labels). The
references keep one normal form for styled text (R-02-05) and one element that draws,
selects and clamps it (R-02-02, R-02-04).

**Do**: make `Runtime::runs` the only source of text content for every component that shows
author text, and one renderer function (`inline::text_element(runs, look)`) the only way to
draw it, with switches for selectable, clamp and link handling. Then V-019 is a catalog
change (children policy `Inline` on `Callout`, `Badge`; inline content in table cells, list
items and titles arrives with cell templates, V-070) plus passing runs instead of a string.

## V-017 Headings and paragraphs

- **Null content**: a `Text` whose content is empty or only null expressions takes no
  height; state it and test it, since half-streamed views are full of them.
- **Long words**: break anywhere when a word is wider than the line (no horizontal
  overflow); test with a 300-character token.
- **Heading levels**: a level outside 1 to 4 is `bad-value` for a constant and clamps at
  run time. The validator's `heading-skip` hint (V-094) arrives with accessibility.
- **Numbers**: use tabular figures in `Stat`, table cells and any `Text` with class
  `tabular` (a new class in the subset) so ticking values do not jitter.

## V-018 Inline styles and links

- **Keyboard**: links in a sentence become Tab stops in document order, with a focus ring
  from the link tokens, and Enter activates (R-02-06). Link focus is pane state keyed like
  `link_look`.
- **Denied targets**: `Host::open` refusing shows nothing today but a diagnostic; add a
  `LinkLook::Refused` flash? No: keep it quiet and let the host decide; a host that never
  opens links should say so through a capability the validator can read (`open: false`
  makes `Link to` a warning at authoring time).
- **Wrapped links**: hover and pressed looks cover every line fragment of the link; the
  test reads fragments, not one rectangle.

## V-019 Inline tags in more places

- `Callout` and `Badge` take the `Inline` children policy. `Button` does not (a label is
  plain text; an icon is a prop).
- `List` items and `Table` cells get inline content through templates (V-021, V-070), not
  by parsing markup out of data: data text is always literal text.

## V-020 Markdown

- **Write the policy** in `docs/spec/catalog.md`:
  - raw HTML is shown as text;
  - images are not loaded; an image shows its alt text in brackets;
  - a link target is passed to `Host::open` exactly like `Link to`, never opened by the
    engine; a target that is a script scheme is dropped at parse;
  - `{braces}` are literal (the body is a literal body in the parser).
- **Streaming** (R-02-10): before handing the body to the library's text view, close what
  the end of the stream left open: an unclosed fence, emphasis marker, link bracket or table
  row is completed in a copy of the text. This is a pure function in views-runtime
  (`markdown::settle(text, complete) -> text`), testable without the UI, applied only while
  the node is not complete.
- **Clamp**: `lines` on `Markdown` waits for the library's text view to report whether it
  was cut; file it as a library request.
- **Size**: the 16 KB text limit applies; say so in the guide.

## V-021 Lists

- `List` keeps `items` for the simple case. Add a child form:
  `<List><Item>text <Strong>inline</Strong><List>...</List></Item></List>` where `Item`
  takes inline content, an optional nested `List`, and optional trailing controls. `For`
  inside `List` yields items. `ordered`, `start`, and `marker="check"` for checklists bound
  to a boolean per item.
- Nesting depth limit 4 (a token-driven indent per level).

## V-022 Quote and figure

- `Quote` (inline children, `by` for the attribution) and `Figure` (any one child plus
  `caption`). Both are thin: tokens for the rule and indent, runs for the text. Low
  priority; do them with V-021.

## V-023 Code

- Map `Code` to the library's code block (R-02-18): highlighting by `lang`, a copy button
  (through `Host::copy`, V-086; hidden when the host denies), optional `numbers`, `wrap`
  (default off, horizontal scroll), `highlight="3,7-9"`, `lines` with "show more" as text
  has.
- **Streaming**: highlight per line with carried state (R-02-17) so settled lines keep
  their colours; only the last line re-highlights as it grows.
- **Colours** are tokens: the library's highlighter maps scopes to theme tokens; nothing in
  this repository names a colour (rule 6). An unknown `lang` is plain text, no error.
- **Selection**: copying a selection keeps indentation and line breaks exactly.

## V-024 Math

- `Math` (block) and `MathInline` (inside `Text`), content literal like `Code`, in a fixed
  TeX subset: fractions, powers and indices, roots, sums and integrals with limits, Greek,
  common operators, matrices (R-02-20 names the commands). A layout tree computed in a
  headless crate (boxes with sizes from font metrics the renderer supplies), drawn by the
  renderer with the text token colour. Unknown commands render as their source in the
  monospaced family with a `bad-math` warning. Copy gives the source.
- This is the largest single item in the group; schedule it last and consider a `Slot`
  until then.

## V-025 Select and copy

- **Tab between cells**: the selection's copy joins cells of one row with a tab and rows
  with a line break (R-02-23). `select.rs` already numbers blocks by paint order; add a
  "same row" mark to table cells.
- **Keep the selection** when a control is pressed: only a press on selectable text or on
  empty pane background clears it.
- **Select all**: the platform shortcut with the view focused selects every selectable
  block of the pane (not the window).
- **Keyboard selection**: shift plus arrows from the last selection end, once the pane has
  a caret position for reading; defer until accessibility (V-094) needs it.
- **Callout** joins through V-019.
- **Lists changing under a selection**: clear the selection when a selected block leaves
  the tree; keep it when blocks are only added after it (streaming).

## V-026 Clamp

- **Fade** instead of an ellipsis: `clamp="fade"` using the library's mask (R-02-24).
- **Links past the cut** are not focusable while clamped.
- **Resize**: the "show more" link appears and disappears as the pane width changes; the
  open state is kept even while the text fits, so narrowing again keeps it open.

## V-027 Badge and Kbd

- `Badge` takes inline content (V-019), an optional `icon`, and truncates with an ellipsis
  in a narrow row (never wraps).
- `Kbd` parses the framework's keystroke grammar (`cmd-k`) and shows platform symbols
  (R-02-27), so `Kbd`, `MenuItem shortcut` and `onKey` share one spelling.
