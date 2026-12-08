# Features

The checklist toward a feature-complete engine: the spec (docs/spec.md, docs/spec/), the gap
list against HTML blocks (docs/parity.md) and the build log (docs/status.md). Order follows
"Order of work" in docs/parity.md. Marks: **done**, **partial** (works with limits, the
limit is named), **missing**. Things a view deliberately never does (scripts, URLs, raw
colors) are not features here; see docs/parity.md.

Updated 8 December 2026: 71 done, 9 partial, 20 missing.

## Engine

| # | Feature | Mark | Notes |
| --- | --- | --- | --- |
| 1 | Markup parser that never fails, every prefix a tree | done | Milestone 0 |
| 2 | Stable node IDs across streaming and edits | done | property tests |
| 3 | Incremental re-parse while streaming | done | #8 |
| 4 | Expressions: operators, lambdas, null-safe | done | views-expr |
| 5 | Step, size and depth limits on formulas and views | done | |
| 6 | State: `local`, `shared`, `data`, with a reactive cache | done | |
| 7 | Patches: a diff of the tree for the renderer | done | |
| 8 | Validator with codes for what a model gets wrong | done | views-catalog |
| 9 | Authoring guide and JSON Schema generated from the catalog | done | `cargo xtask guide` |
| 10 | Host that denies by default (`data`, `query`, `call`, `open`) | done | `Host` |
| 11 | Pending and error state of requests | done | #47 |
| 12 | Host clock, `today()`, `now()` | done | #51 |
| 13 | Shared state pushed to every viewer | missing | #9, waits for a shared-state store |
| 14 | State kept per viewer between sessions | missing | `local` is not saved |
| 15 | `random()` with a host seed | missing | |
| 16 | Undo of state changes | missing | |

## Text and content

| # | Feature | Mark | Notes |
| --- | --- | --- | --- |
| 17 | Headings, paragraphs, size, weight, tone, alignment | done | |
| 18 | Inline bold, italic, underline, strike, code, links | done | #30 |
| 19 | Inline tags inside `Callout`, `Badge`, table cells | missing | |
| 20 | Markdown | done | |
| 21 | Lists | partial | flat only; nested in `Markdown` |
| 22 | Quote, figure with caption | missing | `Markdown` quote only |
| 23 | Code block | partial | no highlighting, copy button or line numbers |
| 24 | Math | missing | |
| 25 | Select and copy text | partial | not in `Callout`; no select-all |
| 26 | Line clamp, expandable text | done | #36 |
| 27 | Badge, Kbd | done | |

## Media and drawing

| # | Feature | Mark | Notes |
| --- | --- | --- | --- |
| 28 | Images from host assets | done | #32 |
| 29 | Icons: the library's whole set | done | 2,380 names |
| 30 | Avatar | done | no avatar group |
| 31 | `Slot`: content the host draws | done | #23 |
| 32 | `Drawing`: shapes and paths bound to data | missing | |
| 33 | `Diagram` from nodes and edges | missing | |

## Forms

| # | Feature | Mark | Notes |
| --- | --- | --- | --- |
| 34 | Text field and text area with `bind` | done | |
| 35 | Number input with min, max, step, prefix, suffix | done | |
| 36 | Checkbox and switch | done | |
| 37 | Slider | done | |
| 38 | Select | done | |
| 39 | Segmented control | done | |
| 40 | Date picker | done | |
| 41 | Label, help text, required mark, error text | done | #53; extended to every control here |
| 42 | `RadioGroup` with help per option | done | this branch |
| 43 | `Rating` | done | this branch; no keyboard yet |
| 44 | `TextField type`: password, email, search | done | this branch |
| 45 | `isEmail()` and `endsWith()` | done | this branch |
| 46 | Submit on Enter (`onSubmit`) | done | #49 |
| 47 | `Form`: one submit, reset, rules (`min`, `max`, length, required, email) | done | #55; a standard line under each field that breaks a rule |
| 48 | Invalid ring on number, select and date fields | missing | the library has no invalid state there |
| 49 | Multi-select, combobox, tag input | done | `Select multiple`, `Combobox` (search, one or several) and `TagInput` (typed tags, each with a remove button) |
| 50 | Time picker, date range, date with a time, month | done | `TimePicker` (text "HH:MM", `step`, 12- or 24-hour clock); `DatePicker range` with `min` and `max`; `DatePicker time` (text "YYYY-MM-DDTHH:MM"); `MonthPicker` (text "YYYY-MM") |
| 51 | Color picker (palette), one-time code | done | `ColorPicker` (stores a palette name, `colors`); `CodeInput` (text of digits, `length`, `groups`, `masked`, `onComplete`) |
| 52 | File through the host | missing | |

## Layout

| # | Feature | Mark | Notes |
| --- | --- | --- | --- |
| 53 | Rows, columns, gap, padding, alignment, wrap | done | |
| 54 | Grid | done | equal columns, `tracks` from 1fr to 6fr, `min` column width, `col-span-N` and `row-span-N`; no per-cell alignment or dense packing |
| 55 | Cards, tabs, accordion, dividers, spacer | done | |
| 56 | Scroll area | done | `direction` vertical, horizontal or both; `max-h-N` grows then scrolls; a `Sticky` first child; no pinned end while streaming, no scroll to an item, no sticky table header |
| 57 | Responsive rules by pane width | done | `sm:` `md:` `lg:` (480, 720, 1024 px) on any class; `Grid cols={{ base, md, lg }}`; the pane's width is measured |
| 58 | `Stack` (overlap), aspect ratio, min and max height | done | `place-*` in nine places; `aspect-W/H` from the `Image ratio` list; `min-h-N`, `max-h-N` |
| 59 | Split panes | missing | |

## Overlays and feedback

| # | Feature | Mark | Notes |
| --- | --- | --- | --- |
| 60 | Tooltip | done | |
| 61 | Dialog bound to state | done | #41 |
| 62 | `confirm()` | done | #38 |
| 63 | Popover | done | #43 |
| 64 | Menu with items | done | #43; no submenus |
| 65 | Toast (`notify`) | done | #38 |
| 66 | Skeleton, spinner, empty text | done | |
| 67 | Sheet (drawer) | missing | |
| 68 | Callout | done | |

## Data display

| # | Feature | Mark | Notes |
| --- | --- | --- | --- |
| 69 | Table with columns, formats, alignment | done | |
| 70 | Table sort, paging, row click, components in cells | done | `sortable` and `sort`; `pageSize` with a range and two buttons; `onRowClick` with `row` and `index`; `Column` children draw components in cells |
| 71 | Charts: bar, line, area, pie | done | one series; `format`, `xFormat`, `colors`; `type="sparkline"`, also inside a `Stat` |
| 72 | Charts: several series, stacked, donut, scatter, legend | done | `y` takes a list of series; `stacked` for bars and areas; no value under the pointer with several series |
| 73 | Stat, progress | done | `ProgressRing`; a null `Stat` shows a dash and a number `delta` an arrow and a tone; a null `Progress` moves |
| 74 | Tree, timeline, steps, breadcrumb, pagination | missing | step 11 |
| 75 | Calendar, board, carousel | missing | step 11 |

## Behaviour

| # | Feature | Mark | Notes |
| --- | --- | --- | --- |
| 76 | `onClick`, `onChange` | done | |
| 77 | Actions: `set`, `toggle`, `append`, `reset`, `query`, `call`, `open` | done | |
| 78 | `onLoad`, once when shown | done | #49 |
| 79 | `Timer` | done | #51 |
| 80 | `If`, `For` | done | |
| 81 | `else`, `Switch`/`Case` | done | this branch: `Else`, with `when` for else-if; a chain stands in for `Switch` |
| 82 | `onKey`, focus, blur, hover events | done | `onKey` with `keys` on the `View`; `onHover` on `Card`, `Row`, `Col`, `Button`; `onFocus`, `onBlur` on text and number fields; no double click |
| 83 | Drag and drop, reorder | missing | |
| 84 | `Define`: reusable templates | missing | step 8 |
| 85 | `Pages` with history | partial | tabs or state with `If` |
| 86 | `copy()`, `download()`, print through the host | missing | |
| 87 | Transitions from motion tokens | missing | step 10 |
| 88 | Text functions | partial | 64 functions; `indexOf`, `padStart`, `padEnd`, `repeat` added on this branch; `title`, `match` missing |
| 89 | Dates, times and durations | done | `formatDate`, `formatTime`, `duration`; both formats read the text the pickers store |
| 90 | Locale formats, time zones by name, relative time | partial | English; reader's offset only |

## Quality

| # | Feature | Mark | Notes |
| --- | --- | --- | --- |
| 91 | Tokens only, no raw colors or sizes | done | enforced by the validator and `style.rs` |
| 92 | Light and dark | done | screenshots of both |
| 93 | Cursors, hover and pressed states | done | this branch: `tests/cursors.rs` checks the hand, the disabled arrow and a sentence link's hover and pressed look |
| 94 | Accessibility tree, focus order, keyboard for every control | partial | roles in the catalog; not exposed; `Rating` lacks keys |
| 95 | Right to left, zoom, reduced motion | missing | |
| 96 | Export as image or PDF for the host | partial | offscreen PNG in tools only |
| 97 | 2,000-node view at 60 frames a second | partial | 24.2 ms on the software renderer |
| 98 | Hermetic tests, no network or real timers | done | |
| 99 | Headless crates without the UI, files, network or processes | done | `cargo xtask deps` |
| 100 | Corpus of views with screenshots for every component | done | `cargo xtask screenshots` |
