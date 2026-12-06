# Strategy: data display (V-069 to V-075)

References: [../references/07-data.md](../references/07-data.md). Tests:
[../qa/07-data.md](../qa/07-data.md).

## Order

1. Table: column templates, sort, paging, row click (V-070), step 5 of `docs/parity.md`.
2. Chart: series, stack, donut, scatter, legend, formats, hover (V-072).
3. Stat and progress polish (V-073).
4. Pagination, breadcrumb, steps, timeline, tree (V-074), then calendar, board, carousel
   (V-075): each maps to a library component.

## V-069, V-070 Table

- **Column templates**. Keep `columns` for the simple case and add child columns:

  ```xml
  <Table rows={data.orders} key="id" sort={local.sort} page={local.page} pageSize={10}
         onRowClick={set(local.open, event.id)}>
    <Column field="name" label="Customer" sortable />
    <Column field="total" label="Total" format="currency" align="right" sortable />
    <Column label="Status"><Badge tone={row.paid ? "success" : "warning"}>{row.status}</Badge></Column>
    <Column label=""><Menu label="..."><MenuItem label="Refund" onClick={call("refund", {id: row.id})} /></Menu></Column>
  </Table>
  ```

  Inside a `Column`, `row` and `index` are in scope as loop variables are in `For`, so cell
  children are ordinary nodes with ordinary state keyed by `(node ID, row key)`. This reuses
  the loop-instance machinery (strategy V-002, V-080) rather than a second mechanism.
- **State slices** (R-07-05), each optional and bindable; unbound, they are renderer state:
  `sort` = `{field, desc}` or null; `page` = a number from 1; `selected` = a list of row
  keys. The table sorts and pages in the runtime (pure functions over the rows, counted in
  steps) unless `manual` is set, in which case the view passes the slices to a `query` and
  the table only draws.
- **Sorting rules**: by the raw field value, never the formatted text; numbers before text;
  null last in both directions; stable; a header click cycles ascending, descending, none;
  `sortBy` on a `Column` gives a formula key.
- **Paging**: the page resets to 1 when the row count shrinks below the page start or the
  sort changes; the pager is the library's (R-07-07) and shows "11 to 20 of 43".
- **Row click**: a press on a control inside the row never counts as a row click; rows get
  the hand cursor and a hover look only when `onRowClick` is set; arrow keys move a row
  focus, Enter activates.
- **Selection**: a leading checkbox column when `selected` is bound; the header checkbox is
  indeterminate when some rows of the page are selected (needs `Checkbox indeterminate`,
  strategy V-036).
- **Also**: `Column width` from size tokens; sticky header inside a `ScrollArea`; a totals
  row as `<Column footer={currency(sum(rows, r => r.total))}>`; horizontal scroll when
  columns exceed the pane (V-056); copy joins cells with tabs (V-025).
- **Limits**: 500 rows by the list limit; with paging only the page's cells are nodes. Over
  the limit, point the author to a grid block (V-109) when both engines are linked.
- **Where**: catalog (`Column`), `table.rs` over the library's data table (R-07-07),
  runtime helpers for sort and page; validator rules (a `Column` outside `Table`, `field`
  and children both absent).

## V-071, V-072 Charts

- **Grammar** (R-07-14): keep `type`, `data`, `x`, `y`; add
  - `y` as a list of fields, or `series="field"` to split rows into series by a field;
  - `stack` (true or `"percent"`); `inner` (0 to 1) on a pie for a donut;
  - `type="scatter"` with numeric `x`, optional `size`; `type="sparkline"` (no axes, small
    height tokens, usable inside `Stat` and table cells);
  - `legend` (auto when more than one series; `none`, `top`, `bottom`, `right`);
  - `format` and `xFormat` naming the formatting functions (`number`, `currency`,
    `percent`, `compact`, `date`);
  - `colors` as a list of palette names, default `chart-1` to `chart-5` in order, cycling
    with a validator hint past five series.
- **Interaction**: hover shows a tooltip with the x label and each series' formatted value
  at the nearest datum (R-07-16); a legend entry toggles its series (renderer state);
  `onPointClick` with `{row, series}` as `event`. All through the library's chart parts.
- **Data hygiene**, in the runtime before drawing: rows whose y is null, text or not finite
  are skipped with one diagnostic per chart; negative values are legal for bars and lines
  and refused for pies (drawn as zero with a diagnostic); more than 12 pie slices fold the
  tail into "Other"; over 500 points is cut by the list limit.
- **Empty state**: no rows draws the chart's box with a muted "No data" (or `empty`), never
  a zero-height hole.
- **Description** (R-07-15): generate one sentence per chart for assistive technology and
  as the `label` default: type, y by x, count, minimum and maximum.
- **Animation** stays off until V-087; then values animate from the previous data by key
  (the x value), not by index.

## V-073 Stat and progress

- `Stat`: `value` null draws a dash; `delta` may be a number, then the sign picks the arrow
  and `tone` unless `tone` is given, and `deltaFormat` formats it; tabular figures; an
  optional `Chart type="sparkline"` child; long values shrink one size step, then truncate.
- `Progress`: clamp to 0 to 100; null or absent `value` is indeterminate; `variant="ring"`
  maps to the library's progress ring (R-07-18); value text ("40%") through `showValue`.

## V-074 Tree, timeline, steps, breadcrumb, pagination

Each is a catalog entry over a library component (R-07-23); the engine's part is binding and
identity.

- `Pagination bind total pageSize`: also used inside `Table`.
- `Breadcrumb items` (texts or `{label, to}`) with `onSelect`; collapses the middle.
- `Steps items current` (index or value), `direction`; done, current, upcoming states;
  `onSelect` when clickable.
- `Timeline items` (`{title, time, description, tone, icon}`) or `TimelineItem` children
  for rich content.
- `Tree items` with a `children` field; `expanded` and `selected` bindable lists of keys;
  arrows, Home, End, typeahead (R-07-21); lazy children by `onExpand` with a `query`.
  Node count against the node limit is by visible rows.

## V-075 Calendar, board, carousel

- `Calendar events` (`{date, title, tone}`), `month` bindable, today from the host clock,
  `onDayClick`, `onEventClick`; "+N more" overflow per day (R-07-25).
- `Board` is two things already planned: a `Grid` of columns and reorderable `For` loops
  with a shared `group` (strategy V-083). Offer it as a component only if the composition
  proves too long for a model to write reliably; measure first.
- `Carousel` children as slides, `bind` to the index, arrows, dots, swipe; no auto-play
  prop (a `Timer` does it, visibly).

## V-109, V-111

- Large tables: an adapter block to the grid engine where both are linked; out of scope for
  this repository alone. Virtualized rows: strategy V-080.

## Risks

- `Column` children make a table a loop; node counts can jump. Count only built cells (the
  current page) and state it in the guide so a model sets `pageSize`.
- Client-side sort over 500 rows by a formula key costs steps; share the step budget per
  frame and fall back to unsorted with a diagnostic rather than a frozen frame.
