# QA plan: data display (V-069 to V-075)

Conventions: [README.md](README.md). Fixtures: `TIX` is `corpus/open-tickets.view`, `LAP` is
`corpus/laptop-comparison.view`, `DASH` is `corpus/sales-dashboard.view`, `REG` is
`corpus/regional-sales.view`.

## V-069 Table

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-069-01 | UI | `rows` of three records; no `columns`. | Columns are the first row's fields, in its order; headers are the field names. |
| Q-069-02 | UI | `columns={["name", "price"]}`; records with `key`, `label`, `format`, `align`. | Only those columns; labels as given; formats applied; `align="right"` right-aligns header and cells. |
| Q-069-03 | UI | Formats: `number` 1234.5; `currency` -5; `percent` 0.256; `date` a date value and the text `2026-03-01`. | `1,234.5`; the documented negative form; `25.6%` or `26%` as documented; a formatted date for both or raw text for the second. |
| Q-069-04 | UI | A row missing a key; a null cell; a nested record in a cell; a list in a cell. | Blank; blank (never the word `null`); a compact text or blank, as documented. |
| Q-069-05 | UI | `rows={[]}` with `empty`; without; `rows={null}`; `rows` a record; rows that are numbers. | Empty text; headers only or nothing; treated as empty; no panic. |
| Q-069-06 | UI | The first row has fewer fields than later rows. | Default columns come from the first row only (documented); later extra fields are not shown. |
| Q-069-07 | UI | A column `key` naming a nested field (`customer.name`). | Works or is blank, as documented. |
| Q-069-08 | UI | A text column holding a number under `format="number"` in some rows and text in others. | Numbers formatted; text shown as is. |
| Q-069-09 | UI | 500 rows by 8 columns. | Draws; record the frame time; over 500 the list limit applies with a diagnostic. |
| Q-069-10 | UI | 20 columns in a 400 px pane; a 500-character cell. | Today: columns squeeze (record). Wanted: horizontal scroll; the long cell wraps or truncates as documented. |
| Q-069-11 | UI | `rows={local.rows}` filled by a held `query`; settle. | Empty or skeleton state, then rows, with no leftover empty text. |
| Q-069-12 | UI | Drag-select two cells and copy. | Cell text in reading order. |
| Q-069-13 | UI | Append a row by an action; change one cell's value. | Only the new row and the changed cell re-evaluate. |
| Q-069-14 | S | `TIX`, `LAP` in both themes. | Header, row dividers and alignment looked at. |
| Q-069-15 | UI | `columns` with a duplicate key; an unknown `format`; `align="center"`. | No panic; `bad-value` for constants. |

## V-070 Table interactions (missing): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-070-01 | UI | Click a sortable header once, twice, three times. | Wanted: ascending, descending, unsorted; an arrow shows the direction; `sort` binding holds `{field, desc}` or null. |
| Q-070-02 | U | Sort a column holding 10, 9, 100, null, "abc". | Wanted: 9, 10, 100, then text, null last; descending keeps null last. |
| Q-070-03 | U | Sort a currency column. | Wanted: by the number, not the formatted text. |
| Q-070-04 | U | Sort rows with equal keys. | Wanted: stable. |
| Q-070-05 | UI | `pageSize={10}` with 43 rows: next, last, a page number. | Wanted: "11 to 20 of 43"; five pages; previous disabled on page 1, next on page 5. |
| Q-070-06 | UI | On page 5, the data shrinks to 12 rows. | Wanted: page becomes 2 (or 1), never an empty page. |
| Q-070-07 | UI | `onRowClick`: click a row; click a button inside a row; drag-select text in a row. | Wanted: the list runs with the row as `event`; the button's list only; no row click. |
| Q-070-08 | UI | Arrow keys and Enter on a table with `onRowClick`. | Wanted: row focus moves; Enter activates. |
| Q-070-09 | UI | A `Column` with a `Checkbox bind={row.done}` and a `TextField bind={row.note}`; type in row 2; sort. | Wanted: the typed text and focus follow the row (keyed by the row key). |
| Q-070-10 | UI | `selected` bound: check two rows, the header box, shift-click a range. | Wanted: a list of keys; header box indeterminate with some selected; range selected. |
| Q-070-11 | UI | Selection, then the rows re-query with one selected row gone. | Wanted: its key is dropped or kept as documented; no checkbox on a wrong row. |
| Q-070-12 | UI | `manual` sort with `onSort={query("orders", {sort: event}, local.rows)}`. | Wanted: the table does not sort; the request carries the slice; the header shows pending. |
| Q-070-13 | UI | Rows stream in while sorted. | Wanted: each new row lands in order; the scroll position holds. |

## V-071 Charts

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-071-01 | S | `DASH`, `REG`: bar, line, area and pie in both themes. | Axes, labels and series colour from tokens; legible in dark; looked at. |
| Q-071-02 | UI | `data={[]}`; `data={null}`; one row. | A box of the chart's height with an empty look, never a crash or zero height; a single bar, a single point, a full pie. |
| Q-071-03 | UI | y values: negative, zero, null, `"12"`, `"abc"`, a very large and a very small number together. | Bars below the baseline; null and text skipped or zero as documented; the axis uses compact labels. |
| Q-071-04 | UI | A pie with a negative value; with all zeros; with 30 slices. | Documented; an empty look; no unreadable label pile-up (record). |
| Q-071-05 | UI | 500 points on a 300 px wide line chart; category labels of 40 characters. | Labels thin out; none overlap; no overflow out of the box. |
| Q-071-06 | UI | `x` or `y` naming a missing field. | An empty chart and a diagnostic, or blank, as documented. |
| Q-071-07 | UI | Each `height` token; `color` each palette name; an unknown colour. | Heights by token; series colour; `bad-value`. |
| Q-071-08 | UI | The data changes (a slider drives it). | Redraws in the same frame with no animation (animation is off). |
| Q-071-09 | UI | Repeated x values. | Documented (stacked at one x, or separate marks). |
| Q-071-10 | UI | Resize the pane from 300 to 1,200 px. | The chart fills the width; nothing clipped. |
| Q-071-11 | UI | `label`. | Drawn; used as the accessible name later. |

## V-072 More charts (missing): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-072-01 | UI | `y={["revenue", "cost"]}` on a bar chart. | Wanted: grouped bars in `chart-1` and `chart-2`; a legend with both names. |
| Q-072-02 | UI | `stack`; `stack="percent"`. | Wanted: stacked totals; each bar full height. |
| Q-072-03 | UI | `series="region"` with rows missing some regions for some x. | Wanted: gaps, not shifted values. |
| Q-072-04 | UI | Click a legend entry. | Wanted: that series hides; the axis rescales; state survives an unrelated edit. |
| Q-072-05 | UI | Hover a bar; move along a line chart with two series. | Wanted: a tooltip with the x label and each series' formatted value at the nearest x. |
| Q-072-06 | UI | `type="pie" inner={0.6}`; `type="scatter"`; `type="sparkline"` inside a `Stat`. | Wanted: a donut; points on two numeric axes; a small line with no axes. |
| Q-072-07 | UI | `format="currency"`. | Wanted: axis and tooltip values as currency. |
| Q-072-08 | UI | Seven series. | Wanted: colours cycle; a validator hint. |
| Q-072-09 | UI | `onPointClick`. | Wanted: `event` is `{row, series}`. |

## V-073 Stat and progress

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-073-01 | UI | `Stat label value delta caption tone`. | Each part drawn; the tone colours the delta (or the value: record). |
| Q-073-02 | UI | `value={null}`; `value=""`; a 40-character value in a 160 px card. | Blank or a dash as documented; no overflow. |
| Q-073-03 | UI | A value that ticks every second (`formatTime(now(), "HH:mm:ss")`). | Digits do not shift sideways (tabular figures wanted; record today). |
| Q-073-04 | UI | Select and copy a stat. | Label and value copied in order. |
| Q-073-05 | UI | `Progress value` of 0, 40, 100, -5, 250, null, `"40"`. | Empty, 40 percent, full, clamped, clamped, documented, documented. |
| Q-073-06 | UI | `Progress` with each tone and a `label`. | Colours by token; the label above or beside. |
| Q-073-07 | UI | A `Timer` raises the value by one every 0.1 s. | Smooth enough steps; `Runtime::evals` rises by one binding per tick. |

## V-074, V-075 (missing): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-074-01 | UI | `Pagination bind={local.p} total={43} pageSize={10}`. | Wanted: five pages; arrows and numbers write the binding; ellipses for many pages. |
| Q-074-02 | UI | `Breadcrumb` with six items in a narrow pane. | Wanted: the middle collapses; the last is the current page and not a link. |
| Q-074-03 | UI | `Steps` with `current` 0, 2, past the end. | Wanted: done, current and upcoming looks. |
| Q-074-04 | UI | `Tree`: arrow right on a closed node, again, arrow left twice, typing a letter. | Wanted: opens; moves to the first child; closes; moves to the parent; jumps. |
| Q-074-05 | UI | `Timeline` with 0, 1 and 50 items. | Wanted: empty text; one marker with no line; all drawn. |
| Q-075-01 | UI | `Calendar` on a fixture date with events on three days and seven events on one day. | Wanted: today marked; "+N more" on the crowded day; month navigation. |
| Q-075-02 | UI | `Carousel` of three slides: next, next, next; arrow keys. | Wanted: stops or wraps as documented; dots follow; the index binding follows. |
| Q-075-03 | UI | A board from two reorderable loops with one `group`: drag a card across. | Wanted: removed from one list and inserted in the other in one undo step. |

## Decisions needed

- Q-069-03 to Q-069-07, Q-069-10; Q-071-03, Q-071-04, Q-071-06, Q-071-09; Q-073-01,
  Q-073-02, Q-073-05.
