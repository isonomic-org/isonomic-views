# QA plan: text and content (V-017 to V-027)

Conventions: [README.md](README.md). Fixtures: `INL` is `corpus/inline-text.view`, `SEL` is
`corpus/selected-text.view`, `STY` is `corpus/text-styles.view`, `MD` is
`corpus/markdown-note.view`.

## V-017 Headings and paragraphs

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-017-01 | S | `STY` in both themes. | Four heading levels in descending size; each `size`, `weight`, `tone` and alignment visibly distinct; looked at. |
| Q-017-02 | UI | `Heading level` 0, 5, 2.5, null, absent. | `bad-value` for constants; draws as a valid level; default 2. |
| Q-017-03 | UI | `<Text>{null}</Text>`, `<Text></Text>`, `<Text> </Text>`. | No text drawn; takes no height (or as documented); no diagnostic. |
| Q-017-04 | UI | `<Text>Total: {local.n} items</Text>` with n = 3, then null. | `Total: 3 items`; `Total: items` with single spaces. |
| Q-017-05 | UI | Text across lines in the source with indentation. | One space where the line breaks were. |
| Q-017-06 | UI | A 300-character word in a 200 px column. | Breaks inside the word; no overflow past the column. |
| Q-017-07 | UI | Emoji, a combining accent, CJK, Arabic and Latin on one line. | Shaped; no missing-glyph boxes for scripts the system has fonts for; line height stable. |
| Q-017-08 | UI | `text-right` in a `Col`; `text-center` inside a `Row` with a `Spacer`. | Aligned within its own box. |
| Q-017-09 | UI | A 16 KB paragraph. | Draws within the frame budget; wraps. |
| Q-017-10 | UI | Stream a paragraph one byte at a time. | Text grows in place; the paragraph above it never moves; no flicker of a partial entity (`&am`). |
| Q-017-11 | UI | `tone` by expression giving an unknown word. | Default tone; no panic. |

## V-018 Inline styles and links

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-018-01 | U | `Runtime::runs` for `a <Strong>b</Strong> c`. | Three runs; the middle bold; single spaces at the joins. |
| Q-018-02 | U | Nested `<Strong><Em>x</Em></Strong>`; 16 levels; 17 levels. | Both flags; all applied; cut at 16 without panic. |
| Q-018-03 | U | `<Strong>a</Strong><Strong>b</Strong>`. | One run `ab` (neighbours never share a style). |
| Q-018-04 | U | `<Strong></Strong>`, `<Strong>{null}</Strong>` between two words. | No empty run; one space between the words. |
| Q-018-05 | U | Whitespace-only gap between two inline tags; none. | One space; no space. |
| Q-018-06 | UI | `INL`: each style on its range. | Bold, italic, underline, strike and monospaced ranges match the source. |
| Q-018-07 | UI | Hover a link; press; release. | Hand cursor; `link_look` goes Rest, Hover, Pressed, Hover; `Host::open(to)` asked once. |
| Q-018-08 | UI | Press a link, drag off, release. | Not followed. |
| Q-018-09 | UI | Press on a link, drag to select text through it, release on the link. | Not followed (text was selected). |
| Q-018-10 | UI | A link that wraps across two lines: hover the second line; hover the gap after the first line's end. | Hover look on the whole link; no hover in the gap outside it. |
| Q-018-11 | UI | Two links with one character between them. | Each hovers alone. |
| Q-018-12 | UI | `Link onClick` and `to`. | The list runs; the host is not asked to open. |
| Q-018-13 | UI | A link inside `Strong` inside `Em`; a `Strong` inside a link. | Styles combine; the click range is the link's. |
| Q-018-14 | U | `Link` in `Link`; `Strong` directly in `Col`; `Button` inside `Text`. | `invalid-child`; `misplaced` with a hint to wrap in `Text`; `invalid-child`. |
| Q-018-15 | UI | A `Link` alone in a `Row`. | Draws as a link; same cursor and states. |
| Q-018-16 | UI | Host refuses `open`. | Nothing opens; a diagnostic; the link returns to Rest. |
| Q-018-17 | UI | Tab to a link in a sentence; Enter. | Wanted: focus ring on the link; Enter follows. Today: not focusable (gap). |
| Q-018-18 | UI | An unrelated edit while a link is pressed. | No stuck pressed state. |

## V-019 Inline tags in more places (missing): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-019-01 | U | `<Strong>` inside `Callout`, `Badge`, a `Card` title, a `List` item, a table cell. | Today: `invalid-child` or `misplaced` each. Wanted: accepted in each. |
| Q-019-02 | UI | A `Callout` with bold, italic, monospaced text and a link. | Wanted: the same runs `Text` draws (compare `Runtime::runs`); the link has the hand cursor and its three looks. |
| Q-019-03 | UI | A `Badge` with `<Strong>`; with a `Link`; with a run longer than the badge. | Wanted: bold; `invalid-child` (no links in a badge); one line, cut with an ellipsis. |
| Q-019-04 | U | `<Button><Link to="x">go</Link></Button>`; `<Strong>` inside a `title="..."` prop value. | `invalid-child`; the prop is literal text and shows the characters. |
| Q-019-05 | UI | Press in a `Text`, drag into a `Callout` with runs, copy. | Wanted: one selection across both; the copied text has no markup and single spaces at the joins. |
| Q-019-06 | UI | A table cell template with a link, 500 rows; Tab through. | Wanted: every link works; frame time inside the budget; focus order by row. |
| Q-019-07 | UI | Stream `<Callout>a <Strong>b` and stop. | Wanted: "a b" with b bold at every prefix; no raw markup. |
| Q-019-08 | UI | A clamp of two lines over a `Callout` with runs. | Wanted: cut on a line break, styles intact, "Show more" works. |
| Q-019-09 | S | A corpus view with runs in each container, both themes. | Wanted: looked at. |

## V-020 Markdown

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-020-01 | S | `MD` in both themes. | Headings, emphasis, nested lists, a quote, inline and block code, a table: looked at. |
| Q-020-02 | UI | Body with `<script>alert(1)</script>` and `<b>x</b>`. | Shown as text or dropped; never interpreted. |
| Q-020-03 | UI | `![alt](https://example.test/x.png)`. | No request of any kind; the alt text or nothing. |
| Q-020-04 | UI | `[link](doc:pricing)`; `[x](javascript:alert(1))`. | A press asks `Host::open("doc:pricing")`; the second is not a link. |
| Q-020-05 | UI | Body containing `{local.x}` and `<Text>`. | Literal text. |
| Q-020-06 | UI | Stream a body cut inside: a fence, `**bo`, `[te`, a table row, a list marker. | Never shows raw unfinished syntax for more than the documented cases; no layout thrash between chunks. |
| Q-020-07 | UI | A table wider than the pane. | Scrolls or wraps; does not widen the pane. |
| Q-020-08 | UI | Drag-select from a `Text` above through the `Markdown` into a `Text` below; copy. | One selection in reading order with line breaks between blocks. |
| Q-020-09 | UI | 16 KB body; one byte more. | Draws; cut with `limit-text`. |

## V-021 to V-024 Lists, quote, code, math

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-021-01 | UI | `List items={["a", "b"]}`; records with `title`, `description`, `badge`, `icon`; `ordered`. | Bullets; each part drawn; numbers. |
| Q-021-02 | UI | `items={[]}` with and without `empty`; `items={null}`. | The empty text; nothing; nothing. |
| Q-021-03 | UI | 12 ordered items; a wrapping item. | Numbers line up for 9 and 10; the wrap aligns with the text, not the marker. |
| Q-021-04 | UI | Nested lists by children. | Wanted: indented levels. Today: `invalid-child`. |
| Q-022-01 | UI | `<Quote by="Ada">text</Quote>`; `<Figure caption="Fig. 1"><Chart ... /></Figure>`. | Wanted: an indented quote with a rule and an attribution line; any one child with a caption under it. Today: `unknown-component`. |
| Q-023-01 | UI | `Code` with tabs, leading spaces, blank lines, `{braces}`, `<tags>`, `&amp;`. | All literal except entities as the parser defines; whitespace kept. |
| Q-023-02 | UI | A 16 KB single line. | Scrolls or wraps as documented; the pane does not widen. |
| Q-023-03 | UI | `lang="rust"`; `lang="nope"`; none. | The label; the label, plain text; no label. |
| Q-023-04 | UI | Select three lines and copy. | Indentation and breaks exact. |
| Q-023-05 | UI | Stream a block line by line. | Wanted: colours of settled lines never change. Today: no colours. |
| Q-023-06 | UI | Copy button. | Wanted: asks `Host::copy`; hidden when denied. |
| Q-024-01 | UI | `<Math>\frac{a}{b} + \sqrt{x^2}</Math>`. | Wanted: typeset; copy gives the source. Today: `unknown-component`. |

## V-022 Quote and figure (missing): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-022-02 | UI | A `Quote` with inline runs and a link; with `by` as text; with no `by`. | Wanted: runs as in `Text`; the attribution on its own line in the muted colour; no empty line. |
| Q-022-03 | UI | A `Quote` inside a `Quote`; a quote of three paragraphs; an empty quote. | Wanted: two rules, two indents; one rule down all three; draws nothing and warns. |
| Q-022-04 | UI | A `Figure` with no child; with two children; with a `Table` wider than the pane. | Wanted: a diagnostic and nothing drawn; `invalid-child`; the table scrolls inside the figure and the caption stays in view. |
| Q-022-05 | UI | A `Figure` around an `Image` that has its own `caption`. | Wanted: as documented (one caption wins, with a warning). |
| Q-022-06 | UI | A caption of 300 characters at a 300 px pane. | Wanted: wraps under the content; never wider than it. |
| Q-022-07 | UI | Select from the paragraph above, through a quote and a caption, to the paragraph below; copy. | Wanted: one selection in document order; the attribution and the caption on their own lines. |
| Q-022-08 | UI | Stream a `Figure` whose child arrives after its opening tag. | Wanted: the caption does not jump when the child appears (space is held by the child's box). |
| Q-022-09 | S | A quote and a figure in both themes. | Wanted: rule and indent from tokens; looked at. |

## V-025 Select and copy

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-025-01 | UI | `SEL`: drag from the middle of one paragraph to the middle of the next; copy. | Highlight in the `selection` token across both; the clipboard has both parts with one line break. |
| Q-025-02 | UI | Drag across `Heading`, `Text`, `Code`, `Stat`, `List`, a `Card` title, `Table` cells and `Markdown`. | Each takes part, in paint order, top to bottom. |
| Q-025-03 | UI | Double click a word; triple click. | Word; block. |
| Q-025-04 | UI | Shift-click after a selection. | Extends to the click. |
| Q-025-05 | UI | A drag that starts on a button's label; on a field's label. | No text selection (labels of controls are not selectable); the button's press behaviour is intact. |
| Q-025-06 | UI | `select-none` on a `Card`; `select-text` on a `Text` inside it. | The card's text is skipped; the inner text is selectable. |
| Q-025-07 | UI | Pointer over selectable text, over a link, over a `select-none` text. | Text cursor; hand; arrow. |
| Q-025-08 | UI | Drag over text, then press the copy shortcut. | The view has the focus; the window's copy receives the text. |
| Q-025-09 | UI | Copy a table row. | Today: cells joined by line breaks or nothing between (record). Wanted: tabs between cells, a line break between rows. |
| Q-025-10 | UI | Select, then press a button. | Today: the selection is lost. Wanted: kept. |
| Q-025-11 | UI | Select text; a `For` above it gains a row; the selected text's own row is removed. | The selection stays on the same text after the insert; clears after the removal; no highlight on the wrong text. |
| Q-025-12 | UI | Select while text streams in below. | The selection is stable; new text is not selected. |
| Q-025-13 | UI | Select across a clamped text. | Copies what is drawn. |
| Q-025-14 | UI | Drag past the bottom of a `ScrollArea`. | Wanted: auto-scroll and extend. |
| Q-025-15 | UI | Select-all shortcut. | Wanted: all selectable text of the pane. |
| Q-025-16 | UI | Theme switch with a selection. | Highlight re-colours; the range is kept. |

## V-026 Line clamp, V-027 Badge and Kbd

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-026-01 | UI | `lines={2}` on a five-line text. | Two lines and an ellipsis. |
| Q-026-02 | UI | `lines` of 1, 10, 0, 11, 2.5, null. | Clamp for 1 and 10; no clamp and `bad-value` (constants) for the rest. |
| Q-026-03 | UI | `line-clamp-3` on a `Col` holding two `Text`s; `line-clamp-7`; `truncate`. | Each text inside clamps; `bad-class`; one line. |
| Q-026-04 | UI | `expandable` on text that is cut; on text that fits; on text that exactly fills N lines. | A link under the first only. |
| Q-026-05 | UI | Press "Show more"; "Show less". | Whole text, then cut again; the link has the hand cursor. |
| Q-026-06 | UI | `more="Read on" less="Fold"`. | Those words. |
| Q-026-07 | UI | Open, then an unrelated edit; open in row 2 of a `For`, then append a row. | Stays open; row 2 stays open, the new row is closed. |
| Q-026-08 | UI | Widen the pane until the text fits, then narrow it. | The link goes and returns; the open state is as documented. |
| Q-026-09 | UI | A clamped text with a link past the cut. | The link cannot be pressed or hovered while hidden. |
| Q-027-01 | UI | `Badge` each tone; long text in a narrow row; `{null}` content. | Tone colours; no wrap past its box (or documented); draws empty or nothing. |
| Q-027-02 | UI | `Kbd` with `cmd-k`, `Ctrl+Shift+P`, `Backspace`, one letter. | Key caps from tokens; readable in both themes. |

## Decisions needed

- Q-022-05: which caption wins when a `Figure` holds an `Image` with a `caption`.
- Q-017-03 (height of empty text), Q-020-02 to Q-020-04 (the Markdown policy),
  Q-023-02 (wrap or scroll), Q-026-08 (open state across resize).
