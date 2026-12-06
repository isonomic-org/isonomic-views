# QA plan: layout (V-053 to V-059)

Conventions: [README.md](README.md). Layout cases read element bounds from the pane's
snapshot; "px" below are logical pixels at scale 1.

## V-053 Rows, columns, utilities

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-053-01 | UI | `Row class="gap-2"` with three badges. | 8 px between each; centred on the cross axis (default `align` center). |
| Q-053-02 | UI | `Col class="gap-3 p-4"` with two texts. | 12 px between; 16 px padding all round; children stretch (default `align` stretch). |
| Q-053-03 | UI | Each spacing step for `gap`, `p`, `px`, `py`, `pt`, `pb`, `gap-x`, `gap-y`. | N times 4 px for N in 0 1 2 3 4 5 6 8 10 12. |
| Q-053-04 | U | `gap-7`, `p-9`, `p-13`, `gap--1`, `p-2.5`. | `bad-class` with the nearest steps as a hint. |
| Q-053-05 | UI | `align` and `justify` each value on `Row` and `Col`; `items-*` and `justify-*` classes; both given. | Positions match; the documented winner when prop and class disagree. |
| Q-053-06 | UI | `Row` with `wrap` and ten 120 px children in a 400 px pane; without `wrap`. | Wraps to rows with the gap on both axes; without: shrinks or clips inside the pane, never draws outside it. |
| Q-053-07 | UI | `Row` with a `flex-1` text of 300 unbroken characters and a button. | The button keeps its size and stays visible; the text wraps or truncates (with `truncate` and `min-w-0`). |
| Q-053-08 | UI | `Spacer` between two texts in a `Row`; two spacers; a spacer in a `Col` with `h-64`. | Pushed apart; space shared; pushes down. |
| Q-053-09 | UI | `w-full`, `w-N`, `max-w-N`, `h-N`, `h-full` for the smallest and largest N. | Sizes N times 4 px; `h-full` without a sized parent has no effect and no error. |
| Q-053-10 | UI | A field in a `Col`; two fields in a `Row`; a button in a `Col`. | Field fills the width; fields share the row; the button keeps its natural width. |
| Q-053-11 | UI | `bg-muted`, `bg-surface`, `bg-accent`, `border`, each `rounded-*`. | Token colours in both themes; radii by token. |
| Q-053-12 | U | `class="gap-2 gap-4"`; `class="p-2 px-4"`. | The documented result (last wins per group). |
| Q-053-13 | UI | Nest `Col` in `Row` in `Col` to depth 32. | Draws; depth 33 is cut by the limit. |
| Q-053-14 | UI | Stream a `Row` child by child. | Earlier children keep their identity; nothing above the row moves. |
| Q-053-15 | UI | An unknown tag between two children. | A visible placeholder; siblings lay out normally. |

## V-054 Grid

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-054-01 | UI | `Grid cols={3} class="gap-3"` with seven cards. | Three equal columns, three rows, the last row one card; gaps 12 px. |
| Q-054-02 | UI | `cols` absent, 1, 6, 0, 7, 2.5, null. | 2; 1; 6; then `bad-value` for constants and a valid fallback at run time. |
| Q-054-03 | UI | `col-span-2` in three columns; `col-span-6` in three columns. | Spans two; clamped to three. |
| Q-054-04 | UI | Cards of different heights in one row. | Equal height per row. |
| Q-054-05 | UI | Six columns in a 240 px pane. | Today: six 30 px columns (recorded). Wanted: `min` drops columns. |
| Q-054-06 | UI | `Grid` whose children come from `For`. | Each row item is a cell. |

## V-055 Cards, tabs, accordion, dividers, spacer

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-055-01 | UI | `Card title description` with children; no title; a title of 200 characters. | Header then content; content only; the title wraps or truncates. |
| Q-055-02 | UI | `Tabs` with three tabs, no `bind`: click the second; redraw; unrelated edit; stream a fourth tab. | Second panel shows and stays selected through all three. |
| Q-055-03 | UI | `bind={local.tab}`: click; set from an action; a value matching no tab; null. | Value is the tab's `value` (or label); the tab follows; first tab shows and state is not overwritten. |
| Q-055-04 | UI | `onChange`. | Runs once per reader change with the value as `event`. |
| Q-055-05 | UI | Focus a tab; arrow right, left, Home, End; Tab. | Moves between tabs (wrapping as the library does); Tab goes into the panel. |
| Q-055-06 | UI | A `Timer` and a text field in tab 2; visit tab 2, type, go to tab 1, wait, return. | The timer stopped while hidden and starts afresh; bound text kept, unbound renderer state fresh. |
| Q-055-07 | UI | Remove the selected tab by an edit. | Another tab is selected; no blank panel. |
| Q-055-08 | UI | Ten tabs in a 300 px pane. | Scrolls or wraps; the selected tab is visible. |
| Q-055-09 | U | `Tab` outside `Tabs`; a `Text` directly in `Tabs`; two tabs with one `value`. | `misplaced`; `invalid-child`; a diagnostic or first wins. |
| Q-055-10 | UI | `Accordion`: click a header; Space; Enter; click again. | Opens and closes; the hand cursor on headers. |
| Q-055-11 | UI | Without `multiple`: open one, open another. With `multiple`: both. | The first closes; both stay open. |
| Q-055-12 | UI | `Section open`; two sections `open` without `multiple`. | Starts open; the documented one is open. |
| Q-055-13 | UI | Open a section, then an unrelated edit; then stream a new section before it. | Stays open; open state stays with its section, not its position. |
| Q-055-14 | UI | `open={local.o}` flips after the reader toggled. | Documented winner. |
| Q-055-15 | UI | A field inside a closed section. | Not built or hidden; not a Tab stop. |
| Q-055-16 | UI | `Divider` in a `Col`; `vertical` in a `Row`; `vertical` in a `Col`. | A horizontal line; a vertical line the row's height; documented. |
| Q-055-17 | S | `corpus/faq.view` (accordion) and `corpus/api-explainer.view` (tabs), both themes. | Looked at. |

## V-056 Scroll area

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-056-01 | UI | `ScrollArea height` each token with content taller than it. | The box has the token's height; content scrolls. |
| Q-056-02 | UI | Wheel; drag the scrollbar; Page down, End, Home with focus inside. | Scrolls each way. |
| Q-056-03 | UI | Content shorter than the height. | No scrollbar; the box keeps its height (or shrinks: documented). |
| Q-056-04 | UI | Scroll halfway; unrelated edit; stream content at the end. | The position is kept. |
| Q-056-05 | UI | A scroll area inside a scroll area: wheel at the inner end. | Chains to the outer only at the end. |
| Q-056-06 | UI | A `Select`, a `Menu` and a `Tooltip` inside, near the bottom edge. | Popups are not clipped by the area. |
| Q-056-07 | UI | Content shrinks while scrolled to the end. | The position clamps; no blank space. |
| Q-056-08 | UI | Wide content (a 20-column table). | Today: squeezed or clipped (record). Wanted: horizontal scroll. |
| Q-056-09 | UI | `follow` with lines appended every tick; scroll up; scroll back to the end. | Wanted: pinned, released, pinned again. |
| Q-056-10 | UI | Tab through fields inside. | The focused field scrolls into view. |

## V-057 to V-059 (missing): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-057-01 | UI | `Grid cols={{ base: 1, md: 2, lg: 4 }}` at pane widths 400, 800, 1,200. | Wanted: 1, 2 and 4 columns. |
| Q-057-02 | UI | `class="gap-2 md:gap-6"` at 400 and 800. | Wanted: 8 px, 24 px. |
| Q-057-03 | UI | Type in a field, then drag the pane across a breakpoint. | Wanted: text, caret and focus kept; node IDs unchanged. |
| Q-057-04 | UI | Two panes of different widths showing one view in one window. | Wanted: each lays out by its own width. |
| Q-057-05 | U | `xl:gap-2`, `md:hover:gap-2`, `md:p-[3px]`. | Wanted: `bad-class`. |
| Q-058-01 | UI | `Stack` with an `Avatar` and a `Badge class="place-top-end"`. | Wanted: the badge on the corner; the stack is the avatar's size. |
| Q-058-02 | UI | Two overlapping buttons in a `Stack`: click the overlap. | Wanted: the topmost (later) one takes it. |
| Q-058-03 | UI | `aspect-16/9` on a `Card`; `min-h-24`, `max-h-24` with content smaller and larger. | Wanted: ratio held; minimum held; capped with clipping or scrolling as documented. |
| Q-059-01 | UI | `Split` with two panes: drag the divider; arrow keys on it; double click. | Wanted: sizes follow within `min` and `max`; keys resize by a step; reset. |
| Q-059-02 | UI | `sizes` bound; an edit elsewhere. | Wanted: sizes kept. |

## V-107 Unknown-tag placeholder

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-107-01 | UI | `<Hologram>hi</Hologram>` between two `Text`s. | A dashed box reading "`<Hologram>` is not available" with "hi" under it; both siblings drawn; `unknown-component`; the result's `ok` is false. |
| Q-107-02 | U | `<Buton>`, `<button>`, `<TEXT>`, `<X>`, `<Zzzzzz>`. | A hint to `<Button>` for the first; wanted for the second and third; no misleading hint for the last two. |
| Q-107-03 | UI | An unknown tag holding a `TextField` bound to `local.a` and a `Button onClick`. | The field and button work; state is kept across an unrelated edit. |
| Q-107-04 | UI | An unknown tag with `bind`, `onClick` and `class`. | No effect and no panic; no `unknown-prop` noise for its props. |
| Q-107-05 | UI | An unknown tag inside `Text`; inside `Tabs`; inside `Select`. | `invalid-child` or `unknown-component` as documented; the parent still draws. |
| Q-107-06 | UI | Stream `<View><Butt`, then `on>x</Button>`. | No placeholder at any prefix: a partial name is held back. |
| Q-107-07 | UI | `<script>alert(1)</script>`, `<style>p{}</style>`, `<iframe src="https://x">`. | Nothing runs or loads. Today: children are drawn like any others, so the body text can show. Wanted: the notice only. |
| Q-107-08 | U | `<div>`, `<img src="a.png">`, `<a href="x">`, `<input>`, `<Video>`. | Wanted: hints to `Col` or `Row`, `Image`, `Link`, `TextField`, `Slot`. |
| Q-107-09 | UI | 500 unknown tags from a `For`. | 500 placeholders or the node limit's cut; frame time inside the budget. Wanted: 20 diagnostics and "and N more". |
| Q-107-10 | UI | The reader-mode switch off. | Wanted: no notice; children drawn in a column; the diagnostic still reported. |
| Q-107-11 | S | A placeholder in both themes at pane widths 300 and 900. | Border and text from tokens; the line wraps; looked at. |

## V-108 Sticky header (missing): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-108-01 | UI | A 100-row `Table` in a `ScrollArea height="md"`; scroll to the end. | Today: the header scrolls away. Wanted: the header stays; the last row is fully visible. |
| Q-108-02 | UI | The same while rows stream in; a cell wider than any before arrives. | Wanted: header and body columns stay aligned at every prefix. |
| Q-108-03 | UI | Three rows in a tall area. | Wanted: no scroll, no divider under the header. |
| Q-108-04 | UI | Scroll by one row; scroll back to the top. | Wanted: the divider appears, then goes. |
| Q-108-05 | UI | Tab to a button in row 40, then Shift+Tab back up to row 1. | Wanted: each focused row is fully visible below the header. |
| Q-108-06 | UI | `<ScrollArea><Sticky>...</Sticky>...`; two `Sticky`; a `Sticky` that is not first. | Wanted: stays; `invalid-child`; `invalid-child`. |
| Q-108-07 | UI | A sticky header taller than the area. | Wanted: as documented (the header is cut, the body keeps a minimum height). |
| Q-108-08 | UI | Press in the header, drag to row 3, copy. | Wanted: one selection in document order. |
| Q-108-09 | UI | A `Popover` opened from a header cell; scroll the body. | Wanted: the popover stays with its trigger. |
| Q-108-10 | S | A scrolled table in both themes (needs a scroll step in `.drag` files). | Wanted: the header is opaque over the rows; looked at. |

## Decisions needed

- Q-107-05: what an unknown tag is inside a parent with a fixed child list. Q-108-07.
- Q-053-05, Q-053-06, Q-053-12; Q-055-12, Q-055-14, Q-055-16; Q-056-03.
