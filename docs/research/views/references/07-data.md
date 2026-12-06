# References: data display (V-069 to V-075)

Paths checked against each repository's default branch on 6 December 2026; `isonomic-ui`
paths are in the sibling checkout at `UI_REF`.

| Ref | Feature | Repository | Path | What to take from it |
| --- | --- | --- | --- | --- |
| R-07-01 | V-069 | TanStack/table | `packages/table-core/src/core/table/constructTable.ts` | A table as a pure function of data, column definitions and state: accessors (including nested keys), cell values against rendered cells. Our `columns` records are a small form of its column definitions. |
| R-07-02 | V-069 | isonomic-ui | `crates/base/src/table.rs`, `crates/component/src/table/table.rs`, `crates/component/src/table/column.rs` | The library's table primitives and columns. |
| R-07-03 | V-069 | zed-industries/zed | `crates/ui/src/components/data_table.rs` | A table in the framework with resizable columns and virtualized rows. |
| R-07-04 | V-069 | emilk/egui | `crates/egui_extras/src/table.rs` | A native table with column sizing policies (auto, remainder, initial, range) and virtual rows. |
| R-07-05 | V-070 | TanStack/table | `packages/table-core/src/features/row-sorting/rowSortingFeature.ts`, `packages/table-core/src/features/row-pagination/rowPaginationFeature.ts`, `packages/table-core/src/features/row-selection/rowSelectionFeature.ts`, `packages/table-core/src/features/column-filtering/columnFilteringFeature.ts` | Each interaction as a feature with its own state slice: sort order with a three-step toggle and multi-sort, page index reset rules when data or filters change, selection keyed by row ID, filters per column. The state shapes to bind. |
| R-07-06 | V-070 | adobe/react-spectrum | `packages/react-aria/src/table/useTable.ts`, `packages/react-aria/src/table/useTableColumnHeader.ts`, `packages/react-aria/src/grid/GridKeyboardDelegate.ts` | Keyboard and announcements: arrow keys between cells, sort from the header with Enter, the sort direction exposed, row selection with Space, focusable children inside cells. |
| R-07-07 | V-070 | isonomic-ui | `crates/component/src/table/data_table.rs`, `crates/component/src/table/state.rs`, `crates/component/src/table/delegate.rs`, `crates/component/src/pagination.rs` | The library's data table with state and a delegate, and its pager: sort and paging exist below us. |
| R-07-08 | V-070 | iced-rs/iced | `widget/src/table.rs` | Columns that each hold a cell view function: the shape of "components in cells" in Rust. |
| R-07-09 | V-071 | recharts/recharts | `src/chart/BarChart.tsx`, `src/cartesian/Bar.tsx`, `src/cartesian/XAxis.tsx`, `src/util/scale/getNiceTickValues.ts` | Charts composed from declarative parts with `dataKey` accessors, the closest web match to `Chart x y`; nice tick values and label thinning. |
| R-07-10 | V-071 | chartjs/Chart.js | `src/core/core.scale.js`, `src/core/core.ticks.js`, `src/plugins/plugin.decimation.js` | Tick generation, auto-skip of crowded labels, and decimation of long series before drawing. |
| R-07-11 | V-071 | isonomic-ui | `crates/component/src/chart/bar_chart.rs`, `crates/component/src/chart/line_chart.rs`, `crates/component/src/chart/area_chart.rs`, `crates/component/src/chart/pie_chart.rs` | The four charts we map to today. |
| R-07-12 | V-071 | plotters-rs/plotters | `plotters/src/chart/context.rs`, `plotters/src/series/histogram.rs`, `plotters/src/series/line_series.rs` | Rust charting: a chart context with coordinate specs and series as iterators of elements. |
| R-07-13 | V-072 | recharts/recharts | `src/component/Legend.tsx`, `src/component/Tooltip.tsx`, `src/chart/ScatterChart.tsx`, `src/polar/Pie.tsx`, `src/util/ChartUtils.ts` | Several series as several child marks, stacking by a shared stack ID, legend and tooltip as parts, donut as an inner radius, scatter with two numeric axes. |
| R-07-14 | V-072 | vega/vega-lite | `src/channeldef.ts`, `src/stack.ts`, `src/compile/legend/parse.ts` | A chart as encodings of fields to channels (x, y, colour, size): one grammar gives grouped, stacked, scatter and heat map, with legends derived from the encoding. The cleanest vocabulary for a model to write. |
| R-07-15 | V-072 | apache/echarts | `src/chart/heatmap/HeatmapSeries.ts`, `src/chart/gauge/GaugeSeries.ts`, `src/component/aria/preprocessor.ts`, `src/component/tooltip/TooltipView.ts` | Gauge and heat map series, an axis tooltip with a crosshair, and a generated text description of a chart for assistive technology. |
| R-07-16 | V-072 | airbnb/visx | `packages/visx-xychart/src/components/XYChart.tsx`, `packages/visx-xychart/src/components/Tooltip.tsx`, `packages/visx-shape/src/shapes/BarStack.tsx`, `packages/visx-legend/src/legends/Legend/index.tsx` | Nearest-datum lookup for hover across several series, shared tooltip, stack layout, legend from a scale. |
| R-07-17 | V-072 | isonomic-ui | `crates/component/src/chart/radar_chart.rs`, `crates/component/src/chart/candlestick_chart.rs`, `crates/extra/src/chart_card.rs`, `crates/extra/src/metric_trend_card.rs` | Further library charts and a metric card with a trend line (sparkline). |
| R-07-18 | V-073 | isonomic-ui | `crates/component/src/meter.rs`, `crates/component/src/rolling_number.rs`, `crates/extra/src/progress_ring.rs`, `crates/base/src/progress.rs` | A meter, a number that rolls between values, and a progress ring: circular progress and animated stats exist in the library. |
| R-07-19 | V-073 | adobe/react-spectrum | `packages/react-aria/src/progress/useProgressBar.ts`, `packages/react-aria/src/meter/useMeter.ts` | Progress against meter: determinate, indeterminate, value text for assistive technology. |
| R-07-20 | V-073 | zed-industries/zed | `crates/ui/src/components/progress/circular_progress.rs` | Circular progress drawn in the framework. |
| R-07-21 | V-074 | adobe/react-spectrum | `packages/react-aria/src/tree/useTree.ts`, `packages/react-aria/src/breadcrumbs/useBreadcrumbs.ts` | Tree keyboard (arrows expand, collapse and move; typeahead; selection) and breadcrumbs with the current page marked. |
| R-07-22 | V-074 | mui/material-ui | `packages/mui-material/src/Stepper/Stepper.js`, `packages/mui-material/src/usePagination/usePagination.js`, `packages/mui-material/src/Breadcrumbs/Breadcrumbs.js` | Steps (linear, non-linear, vertical), the page list with ellipses (sibling and boundary counts), and breadcrumbs that collapse the middle. |
| R-07-23 | V-074 | isonomic-ui | `crates/base/src/tree.rs`, `crates/component/src/timeline.rs`, `crates/component/src/breadcrumb.rs`, `crates/base/src/pagination.rs`, `crates/extra/src/checkpoint_timeline.rs` | The library has tree, timeline, breadcrumb, pagination and a stepper folder: step 11 is mapping work. |
| R-07-24 | V-074 | zed-industries/zed | `crates/ui/src/components/tree_view_item.rs` | A tree row with disclosure, indent guides and selection in the framework. |
| R-07-25 | V-075 | fullcalendar/fullcalendar | `packages/preact/src/daygrid/components/DayGridView.tsx`, `packages/preact/src/DateProfileGenerator.ts` | A month grid with events laid out in rows, "+N more" overflow, and date ranges per view. |
| R-07-26 | V-075 | davidjerleke/embla-carousel | `packages/embla-carousel/src/components/EmblaCarousel.ts`, `packages/embla-carousel/src/components/ScrollSnaps.ts`, `packages/embla-carousel/src/components/DragHandler.ts` | A carousel as scroll snaps with drag physics, loop and alignment. |
| R-07-27 | V-075 | atlassian/pragmatic-drag-and-drop | `packages/core/src/adapter/element-adapter.ts`, `packages/live-region/src/index.tsx` | Board drag and drop on a small core with announcements. See also R-08. |
| R-07-28 | V-075 | isonomic-ui | `crates/base/src/calendar.rs`, `crates/extra/src/assignment_board.rs`, `crates/component/src/carousel` | The library's calendar, a board and a carousel. |
| R-07-29 | V-111 | TanStack/virtual | `packages/virtual-core/src/index.ts` | Row virtualization for long tables. |
| R-07-30 | V-111 | isonomic-ui | `crates/base/src/virtual_list.rs`, `crates/component/src/virtual_list.rs` | The library's virtual list. |
| R-07-31 | V-109 | glideapps/glide-data-grid | `packages/core/src/data-editor/data-editor.tsx` | A grid that owns no data: it asks for a cell by column and row when the cell comes into view, so a million rows cost nothing until seen. The contract an adapter needs. |
| R-07-32 | V-109 | ag-grid/ag-grid | `packages/ag-grid-community/src/interfaces/iRowModel.ts`, `packages/ag-grid-community/src/rendering/rowRenderer.ts` | Row models (all rows in memory, or blocks fetched as the reader scrolls) behind one interface, and a renderer that only knows a range of row indexes. |
| R-07-33 | V-110 | isonomic-ui | `crates/component/src/progress/progress_circle.rs` | The library's ring: a value, a colour, a size, an unknown-value mode, a spoken label, and child content drawn in the middle. `ProgressRing` is a mapping. |
| R-07-34 | V-110 | mui/material-ui | `packages/mui-material/src/CircularProgress/CircularProgress.js` | One component for a known and an unknown value; the role and current value assistive technology reads. |
| R-07-35 | V-110 | ant-design/ant-design | `components/progress/Circle.tsx` | A ring with a gap (a gauge), steps, and a formatted value in the centre. |
| R-07-36 | V-109 | isonomic-ui | `crates/component/src/table/delegate.rs` | The library's own data table asks a delegate for counts and cells: a middle step for tables of a few thousand rows before another engine is needed. |

## Reading notes

- **State slices** (R-07-05): sorting, paging, selection and filters are each a small record
  (`[{id, desc}]`, `{pageIndex, pageSize}`, `{rowId: true}`). Exposing them as bindable
  state lets a view drive a server-side `query` with the same props that drive client-side
  sorting.
- **Encodings** (R-07-14): `x`, `y`, `color`, `size` as field names covers grouped, stacked,
  scatter and heat map without a prop per chart kind. `Chart` already has `x` and `y`;
  adding `series` (a field) and `stack` follows this grammar.
- **Raw value sorting**: every reference sorts by the accessor value, never the formatted
  text; nulls go last in both directions.
- **Chart descriptions** (R-07-15): a generated sentence per chart ("Bar chart of revenue by
  month, 12 values, highest June") is the accessible fallback and is cheap to produce from
  the same data.
- **Large tables pull, small tables are given** (R-07-31, R-07-32, R-07-36): past a few
  hundred rows every reference stops taking a list and starts asking for a range. `Table`
  takes a list; a grid block must instead name a host data source and let the grid ask.
- **A ring is the bar in another shape** (R-07-33 to R-07-35): same value, range, tone and
  spoken text; the only new parts are the size and the centre content.
