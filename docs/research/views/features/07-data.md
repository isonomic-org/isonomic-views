# Features: data display (V-069 to V-075)

Tables, charts, headline numbers and the larger display components that are still missing.
Renderer: `views-gpui/src/{table,display}.rs`; catalog: `components/input_display.rs`. Spec:
`docs/spec/renderer.md` ("Mapping"), `docs/parity.md` section 6.

| ID | Feature | Mark | Priority |
| --- | --- | --- | --- |
| V-069 | Table with columns, formats, alignment | done | P0 |
| V-070 | Table sort, paging, row click, components in cells | missing | P1 |
| V-071 | Charts: bar, line, area, pie | done | P0 |
| V-072 | Charts: several series, stacked, donut, scatter, legend | missing | P1 |
| V-073 | Stat, progress | done | P0 |
| V-074 | Tree, timeline, steps, breadcrumb, pagination | missing | P3 |
| V-075 | Calendar, board, carousel | missing | P3 |

## V-069 Table

- **What**: `Table rows` (a list of records), `columns` (field names, or records `{key,
  label, format: number|currency|percent|date, align: left|right}`; default: the first
  row's fields), `empty` text. Cells are selectable text (V-025).
- **Interactions**: select and copy cell text. Nothing else today.
- **Edge cases**: rows that are not records (numbers, null); a row missing a key (blank);
  a `key` naming a nested field (`customer.name`: supported?); a column with mixed types
  under a `number` format; 500 rows (the list limit) by 20 columns against the node and
  frame budgets; a table wider than the pane (no horizontal scroll, V-056); very long cell
  text (wrap or truncate?); `columns` empty; default columns when the first row is sparse;
  rows arriving through `query` (pending, then rows); numbers right-aligned by default?;
  negative currency; a date held as text.
- **While streaming**: `rows` from literal state streams as the starting record arrives;
  from `data` it appears whole.
- **Source and tests**: `table.rs`; corpus `open-tickets.view`, `laptop-comparison.view`.

## V-070 Table interactions (missing)

- **Wanted**:
  - **Sort**: click a header to sort ascending, again descending, again none; an arrow in
    the header; sort held in renderer state or bound (`sort={local.sort}`); stable; null
    last; compare by the raw value, not the formatted text.
  - **Paging**: `pageSize`, a pager under the table, "1 to 10 of 43"; page bound or kept.
  - **Row click**: `onRowClick` with the row as `event`; a hover look; the hand; keyboard
    (arrows move the row focus, Enter activates).
  - **Selection**: a checkbox column bound to a list of keys; select all on the page;
    shift-click ranges.
  - **Components in cells**: a column with a child template (`<Column key="status"><Badge
    tone={...}>{row.status}</Badge></Column>`), so a cell can hold a badge, a button, a menu,
    a progress bar, a checkbox bound to the row.
  - **Also**: filter text, sticky header, a totals row, column widths from tokens, empty and
    loading rows, tab between cells when copied.
- **Edge cases to design for**: sort while rows stream in; a sort key that is a formula; a
  page past the end after a filter; a click on a button inside a row (must not also be a row
  click); selection that survives a re-query (keyed by a row key, not the index); state of a
  component in a cell after sorting (keyed by row key).

## V-071 Charts

- **What**: `Chart type` (bar, line, area, pie), `data`, `x`, `y`, `color` (palette, default
  `chart-1`), `height` (xs to xl), `label`. One series. The appear animation is off.
- **Interactions**: none today (no hover values).
- **Edge cases**: empty data (an empty state, not a crash); one point (a line with one
  point); negative values in a bar and in a pie; NaN, null and text in `y`; 500 points on a
  narrow pane (label thinning); very long category names; `x` values that repeat; a pie of
  30 slices (group the tail?); all zeros; huge and tiny numbers on the axis (compact
  format); dark mode contrast of series colours; `y` naming a missing field.
- **Source and tests**: `display.rs`; corpus `sales-dashboard.view`, `regional-sales.view`.

## V-072 More charts (missing)

- **Wanted**: several series (`y={["revenue", "cost"]}` or `series`), stacked and grouped
  bars, stacked area, donut (`inner`), scatter (two numeric axes, optional size), sparkline
  (no axes, inline in a `Stat` or a table cell), gauge, heat map; a legend that toggles a
  series; axis titles and value formats (`format="currency"`); hover values (a tooltip and a
  crosshair); click a mark (`onPointClick` with the record); the appear animation from
  motion tokens (V-087); a text summary for assistive technology (V-094).
- **Edge cases to design for**: series of different lengths; a legend with 12 entries; a
  stack with negative parts; a time axis with gaps; a log scale (not offered at first).

## V-073 Stat and progress

- **Stat**: `label`, `value`, `delta` (text like `+4%`), `caption`, `tone`. Selectable.
  - **Edge cases**: a value that is null (blank or a dash?); a long value on a narrow card
    (shrink, wrap or truncate); `delta` sign and tone are the author's (no automatic arrow);
    numbers should use tabular figures so a ticking value does not jitter.
- **Progress**: `value` 0 to 100, `label`, `tone`.
  - **Edge cases**: below 0, above 100, NaN, null (indeterminate?); a value that changes
    every frame from a `Timer` (animate or jump, V-087); no circular variant.

## V-074 Tree, timeline, steps, breadcrumb, pagination (missing)

- **Wanted**: one component each.
  - `Tree`: nested items from data (`children` field), expand and collapse, selection,
    arrow-key navigation, lazy children through `query`.
  - `Timeline`: dated items in order with a marker, a title and content.
  - `Steps`: numbered stages with a current one (done, current, upcoming), horizontal or
    vertical, optionally clickable.
  - `Breadcrumb`: a path of links with a separator and a collapsed middle.
  - `Pagination`: page numbers with previous and next, bound to a number; used by V-070.

## V-075 Calendar, board, carousel (missing)

- **Wanted**:
  - `Calendar`: a month grid with events from data, today from the host clock, navigation
    by month, `onDayClick`, `onEventClick`.
  - `Board`: columns of cards from data grouped by a field; drag a card between columns
    (V-083) writing the field.
  - `Carousel`: one item at a time from children or data, previous and next, dots, swipe,
    arrow keys; no auto-play without a `Timer`.

## Not in the checklist

| ID | Feature | Mark | Note |
| --- | --- | --- | --- |
| V-109 | Large tables through the grid engine | missing | parity 6: a grid block through an adapter where both engines are linked |
| V-110 | Circular progress | missing | parity 6 |
| V-111 | Virtualized long lists (`For` over hundreds of rows) | missing | PROGRESS item 5 |

### V-109 Large tables through the grid engine

- **Wanted**: data too large for `Table` (thousands of rows, editing, frozen columns,
  formulas per cell) shown by the separate grid engine inside a view, "through an adapter
  where both engines are linked" (`docs/parity.md`, section 6).
- **Where `Table` stops today**: `rows` is cut at the list limit (500) with `limit-list`
  ("only the first 500 items are shown"); every row is drawn, none virtualized; there is no
  sort, paging or editing (V-070). The source limit (256 KB) bounds literal data, so large
  data can only come from `data` or `query`.
- **What this repository can decide alone**: how a view names such a block, what the host
  is asked, what the reader sees when the grid engine is not linked, and how a `Table`
  that hits its limit tells the author. The grid itself is the other engine's research.
- **Edge cases**: the same view opened on a host with and without the grid engine; a grid
  inside a `For`; a grid whose data name is denied; selection in the grid driving a chart
  in the view (state has to cross the boundary); export (V-096); focus entering and
  leaving the grid by Tab; themes and tokens across two engines.

### V-110 Circular progress

- **Wanted**: a ring filled to a percentage, with an optional value or label inside, for
  dashboards and timers where a bar is the wrong shape. Today `Progress` is a bar only
  (`value` 0 to 100, `label`, `tone`); `Spinner` is the only round indicator and has no
  value.
- **Edge cases**: 0 and 100 (an empty and a closed ring); values outside the range and
  null (as the bar: clamped); a value that changes every 0.1 s (no animation backlog); a
  label wider than the ring; sizes; tone; a ring with no known value (that is `Spinner`);
  reduced motion (V-095); right to left (the fill direction).
- **Source today**: `Progress` in `views-catalog/src/components/input_display.rs`; the
  library has a ring (R-07-33).

### V-111 Virtualized long lists

- **Wanted**: a `For` over hundreds of rows inside a `ScrollArea` builds and draws only
  the rows in view, with every row's state kept.
- **Today**: a `For` builds every instance; a list over 500 is cut with `limit-list`; a
  2,000-node view takes 24.2 ms a frame on the software renderer (V-097). Lists of a few
  hundred rich rows are therefore the practical ceiling.
- **Edge cases**: rows of different heights; a row whose height changes (a clamp opens, an
  image decodes); typed text, focus or an open popover in a row that scrolls away;
  `Timer`s and requests inside unbuilt rows (do they run?); find-by-typing and "select
  all" over unbuilt rows; Tab from the last built row; rows appended while streaming with
  the reader at the bottom, and with the reader in the middle; a jump to the end; the
  scroll bar's size when heights are estimates; text selection across unbuilt rows; an
  `If` around the loop toggling.
- **Depends on**: keyed loop instances (strategy V-002, V-080).

## Interactions in this group

| Interaction | Trigger | Result | Feature |
| --- | --- | --- | --- |
| Read a table | none | rows in order, formats applied, empty text when none | V-069 |
| Copy cells | drag and copy | cell text in reading order | V-069, V-025 |
| Sort (wanted) | click a header | rows reorder, arrow shows | V-070 |
| Page (wanted) | pager | next rows | V-070 |
| Activate a row (wanted) | click, Enter | `onRowClick` with the row | V-070 |
| Hover a mark (wanted) | pointer over a chart | value tooltip | V-072 |
| Toggle a series (wanted) | click a legend entry | series hides or shows | V-072 |
