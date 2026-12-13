# Parity with HTML blocks

What an HTML block (HTML, CSS and script in a sandboxed frame) can do, what a view can do today
(catalog 0.1), and what is missing. This list orders the work after Milestone 1. A row is done
when a model can write it, it streams, it survives edits with its state, and it has a corpus
view and a screenshot.

Marks: **yes** works today; **part** works with limits; **no** missing; **host** deliberately
goes through the host; **never** deliberately not offered.

## What stays different on purpose

A view has no script, no network, no URLs, no raw colors or sizes, and no ambient authority.
Parity means the same things a person can see and do, reached through components, formulas,
actions and the host. It does not mean running arbitrary code.

| HTML block | View | Mark |
| --- | --- | --- |
| Arbitrary JavaScript | Pure formulas and declarative actions | never |
| `fetch`, WebSocket | `data`, `query`, `call` through the host | host |
| `<iframe>`, embeds, audio, video, camera, location | A `Slot` the host draws | host |
| Any CSS color, font or pixel size | Design tokens only | never |
| External images by URL | Host-resolved assets | host |

## 1. Text and content

| Feature | Today | Mark | Missing |
| --- | --- | --- | --- |
| Headings | `Heading` levels 1 to 4 | yes | |
| Paragraphs, size, weight, tone, alignment | `Text`, text utilities | yes | |
| Bold, italic, underline, strike-through, code and links inside a sentence | `Strong`, `Em`, `Underline`, `Strike`, `Mono`, `Link` inside `Text` and `Heading`, with expressions | yes | inline tags inside `Callout`, `Badge` and table cells |
| Lists | `List` (flat), nested only in `Markdown` | part | nested lists, items with children and actions |
| Block quote, footnote, definition list, figure with caption | `Markdown` quote only | part | `Quote`, `Figure` |
| Code block | `Code`, language shown as a label | part | syntax highlighting, copy button, line numbers |
| Math | | no | typeset formulas |
| Selecting and copying text | Drag across `Text`, `Heading`, inline text, `Code`, `Stat`, `List`, `Card` titles, `Table` cells and `Markdown`; copy in reading order; `select-none`, `select-text` | part | `Callout` text; tab between the cells of a row when copied; keep the selection when a control is pressed; select all; touch handles |
| Truncation | One line (`truncate`); N lines (`lines`, `line-clamp-N`); `expandable` with a link that shows the rest | yes | a fade instead of an ellipsis; clamping `Markdown` |

## 2. Media and drawing

| Feature | Today | Mark | Missing |
| --- | --- | --- | --- |
| Images | `Image` (host asset; fit, ratio or height, rounding, caption, placeholder with alt text); `Avatar` asset | yes | a width smaller than the container; zoom on click |
| Icons | The library's icon set | yes | |
| Vector drawing (SVG, canvas) | | no | `Drawing` with shapes, paths and text bound to data |
| Diagrams (flow, sequence, tree) | | no | `Diagram` from nodes and edges |
| Maps | | no | host slot |

## 3. Forms

| Feature | Today | Mark | Missing |
| --- | --- | --- | --- |
| Text, multi-line, number, checkbox, switch, slider, select, segmented, date | Ten inputs with `bind` and `onChange` | yes | |
| Radio group (vertical, with descriptions) | `RadioGroup` (vertical or horizontal, a line of help per option) | yes | |
| Multi-select, searchable select, tags | `Select multiple` (a list of values); `Combobox` with a search box, one value or several; `TagInput` for tags the reader types, each with a remove button | yes | chips inside the trigger of a list that takes several |
| Password, email, url, phone and search field types | `type` on `TextField`: password (with show/hide), email, url, tel, search; `isEmail()` | yes | |
| Time, date and time, date range, month | `DatePicker` (one day, a first and a last day with `range`, or a day and a time of day with `time`; `min`, `max`); `TimePicker`; `MonthPicker` | yes | a range with times; a week picker; arrow keys in the month grid |
| Color, rating, one-time code, file | `Rating` | part | `ColorPicker` (palette), `CodeInput`, file through the host; keys on `Rating` |
| Validation and error text | `Form` checks `required`, `minLength`, `maxLength`, `min`, `max` and `type="email"` before it submits and shows a line under each field that breaks one; `error` (a formula that gives the text) for any other rule; a danger ring on text fields | part | a pattern rule; the author's own words for a standard line; the ring on number, select and date fields |
| Submit on Enter, submit and reset a group | `Form` (`onSubmit`, `onReset`), `Button type` submit and reset, Enter in a field; `onSubmit` on single fields | yes | the fields' values as one `event`; reset of shared state |
| Help text, required mark, field layout | `label`, `description`, `required` and `error` on fields, `SegmentedControl`, `RadioGroup` and `Rating`; `description`, `required` and `error` on `Checkbox` and `Switch` | part | `Field` wrapper around any control |

## 4. Layout

| Feature | Today | Mark | Missing |
| --- | --- | --- | --- |
| Flex rows and columns, gap, padding, alignment, wrap | `Row`, `Col`, utilities | yes | margin is replaced by gap (by design) |
| Grid | Equal columns 1 to 6, `col-span`, `row-span`, `min`, `tracks` | yes | per-cell alignment, dense packing |
| Responsive layout | `sm:` `md:` `lg:` prefixes, `Grid cols` by width | yes | a `Row` that becomes a `Col` |
| Scrolling | Vertical, horizontal, both; `max-h-*`; `Sticky`; a table's rows under its header (`height`) | part | a table header that sticks inside an outer `ScrollArea`, pinned end, scroll to an item |
| Aspect ratio, min and max height | `aspect-*`, `min-h-*`, `max-h-*` | yes | |
| Layering (absolute, z-index) | `Stack` with `place-*` | yes | |
| Tabs, accordion, cards, dividers | Yes | yes | vertical tabs, card footer and actions |
| Split panes, sidebars | | no | `Split` |

## 5. Overlays and feedback

| Feature | Today | Mark | Missing |
| --- | --- | --- | --- |
| Tooltip | `Tooltip` | yes | |
| Dialog, confirm | `Dialog` bound to state, with view content inside; `confirm(text)` in actions | yes | closing one dialog under another without closing both; a footer that stays in place while the content scrolls |
| Popover, dropdown menu, context menu | `Popover` with view content; `Menu` with `MenuItem` | yes | submenus, shortcut hints, a context menu on right-press |
| Drawer / sheet | | no | `Sheet` |
| Toast | `notify(text, tone?)` action | yes | an action button on the toast |
| Loading, empty and error states | `Skeleton`, `Spinner`, `empty`; `request.NAME.pending` and `.error` for `query` and `call` | yes | timeouts and cancelling a request |

## 6. Data display

| Feature | Today | Mark | Missing |
| --- | --- | --- | --- |
| Table | Columns, formats, alignment, empty text; sort by a header, pages, row click, components in `Column` cells; filter by text, rows by keyboard, a totals row, a header that stays over its scrolling rows (`height`), dotted keys | part | row selection, a header that sticks inside an outer `ScrollArea`, sideways scroll and wrapping inside a table |
| Charts | Bar, line, area, pie, donut, scatter; several series, stacked, legend | part | gauge, heat map, hover values with several series, appear animation |
| Stat, progress, badge, avatar, callout | Yes, with a progress ring and a sparkline in a stat | yes | avatar group |
| Tree, timeline, steps, breadcrumb, pagination, calendar, board, carousel | | no | one component each |
| Large tables and grids | | no | a grid block through an adapter where both engines are linked |

## 7. Behaviour

| Feature | Today | Mark | Missing |
| --- | --- | --- | --- |
| Click, change | `onClick`, `onChange` | yes | |
| Run when first shown | `onLoad` on `View`, once; `call` and `open` need a `confirm` first | yes | |
| Hover, focus, blur, key presses, double click | `onKey` with `keys` on `View`; `onHover` on `Card`, `Row`, `Col`, `Button`; `onFocus`, `onBlur` on text and number fields | part | double click; key events on single controls |
| Drag and drop, reorder | | no | reorderable `For`, `onDrop` |
| State, derived values | Three scopes, reactive cache | yes | |
| State kept per viewer between sessions | `local` is not saved | no | a saved per-viewer scope |
| Time: clocks, countdowns, polling, delays | `today()`, `now()`, `formatTime`, `duration`; `Timer` (`every`, `repeat`, `running`); the host gives the time | yes | `after(ms, action)` (use `Timer repeat={false}`) |
| Random numbers | | no | `random()` with a host seed |
| Conditions and loops | `If`, `Else` (with `when` for else-if), `For` | yes | `Switch`/`Case` (an `Else when` chain does the same) |
| Reusable pieces | | no | `Define` a template with parameters, use it as a tag |
| Navigation between pages | `Tabs` or state with `If` | part | `Pages` with history and back |
| Copy to clipboard, download, print | | no | `copy(text)`, `download(name, text)` and print through the host |
| Animation and transitions | Spinner and skeleton only | no | enter, leave and value transitions from motion tokens |
| Undo | | no | undo of state changes per view |
| Text functions | 64 functions in all, with `indexOf`, `padStart`, `padEnd` and `repeat` | part | `title`, `match` (bounded) |
| Locale and time | English; dates; time of day at the reader's offset | part | locale formats, zones by name, relative time |

## 8. Quality

| Feature | Today | Mark | Missing |
| --- | --- | --- | --- |
| Accessibility | Roles and labels in the catalog; not exposed | no | accessibility tree, focus order, keyboard for every control |
| Cursors, hover and pressed states | Every pressable control shows the hand, disabled ones the arrow; links in a sentence light and press; checked by `tests/cursors.rs` | yes | rating stars and date field are not observable for a test |
| Right to left, zoom, reduced motion | | no | follow the host's settings |
| Streaming, state kept across edits, limits, sandbox | Yes | yes | (ahead of HTML blocks) |
| Export as image or PDF | Offscreen PNG in tools only | part | `ViewPane` export for the host |
| 2,000-node view at 60 frames a second | 24.2 ms on the software renderer; `views-report` prints the frame rate while state changes | part | measure on a real GPU, then virtualize long lists |

## Order of work

1. **Everyday content**: inline spans in `Text` (done, #30); `Image` (done, #32); text
   selection and copy (done, #34); line clamp (done, #36).
2. **Overlays and feedback**: `notify` and `confirm` (done, #38); `Dialog` (done, #41); `Popover` and
   `Menu` (done, #43); pending and error state for `query` and `call` (done, #47).
3. **Time and events**: `onLoad`, `onSubmit` and Enter (done, #49); `today()`, `now()` and
   `Timer` (done, #51); `onKey`, focus and hover events (done).
4. **Forms**: help, required mark and error text (done, #53); `RadioGroup`, field types and
   `Rating` (done); `Form` with rules (done, #55); multi-select and combobox (done); tag input (done); time and range
   pickers (done); a date with a time and a month picker (done).
5. **Tables and charts**: sorting, paging, row actions and cells with components (done); several
   series, stacked, donut, scatter and legend (done); sparkline and formats (done).
6. **Layout**: responsive utilities (done); grid tracks (done); `Stack` (done); horizontal
   scroll (done); sticky header (done, not yet for `Table`); aspect ratio (done).
7. **Accessibility** and the interaction-state audit.
8. **Reuse and structure**: `Define`; `else` (done); `Pages`; reorderable lists; saved per-viewer
   state.
9. **Drawing**: `Drawing`, `Diagram`; math; syntax highlighting.
10. **Motion and polish**: transitions; locale and time zones; export; undo; right to left.
11. **More components**: tree, timeline, steps, breadcrumb, pagination, calendar, board,
    carousel, split panes.

Each step is one or more issues, and each new component or action is a
catalog change with a version step agreed with the chat project where the contract changes.
