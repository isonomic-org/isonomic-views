# Features

What a view can use and what the engine does. The spec ([docs/spec.md](docs/spec.md)) has the
details and limits of each; [docs/spec/catalog.md](docs/spec/catalog.md) describes every
component.

## Engine

- A markup parser that never fails: every prefix of a document gives a tree.
- Incremental parsing while the source streams in, with stable node IDs across streaming and
  edits, so component state survives.
- Formulas with operators, lambdas and null-safe access, with step, size and depth limits.
- State in `local`, `shared` and `data` scopes, with a reactive cache. A shared store can push
  changes to every viewer.
- A host that denies by default for `data`, `query`, `call`, `open`, images and slots, with
  pending and error state for requests.
- A validator with machine-readable diagnostics, and an authoring guide and JSON Schema
  generated from the catalog.
- Templates with parameters (`Define`), filled in where they are used.
- Safe repairs of the mistakes models make most, each reported.
- Finding views in a streaming reply that mixes prose and views.
- A writability check: briefs and collected answers scored for validity, runtime errors,
  accessibility and length, per catalog version.

## Text and content

- Headings, paragraphs, inline styles and links, Markdown, lists, code, badges and key caps.
- Selecting and copying text, cutting it after a number of lines, and expandable text.
- Math from a subset of TeX notation, inline or on its own line, with a spoken form.
- Labelled facts, and citations numbered by first use with a list of sources.

## Media

- Images and avatars from host assets, the component library's icon set, and `Slot` for content
  the host draws, such as video, a map or an embedded page.
- Drawings of rectangles, circles, lines, paths and text bound to data, with pressable shapes.
- Diagrams laid out from nodes and edges: flows, trees and sequences.
- Carousels of slides, and galleries of pictures with a viewer that steps through them.

## Forms

- Text fields (plain, password, email, web address, phone, search), text areas, number fields,
  checkboxes, switches, sliders, segmented controls, toggle buttons and groups, radio groups
  and ratings.
- Selects for one or several values, comboboxes with search, and tag inputs.
- Date, date range, date with time, time and month pickers, color pickers and one-time codes.
- Labels, help, required marks and error text; `Form` with rules, one submit and a reset.
- File inputs that ask the host for files, by a press or a drop, and keep a name, size, type
  and asset handle for each, never a path.

## Layout

- Rows, columns, grids with tracks and spans, cards, tabs, accordions, dividers, `Stack` and
  scroll areas with a sticky header.
- Split panes with handles the reader drags or moves with the keys.
- Responsive classes by the width of the pane, aspect ratios, and minimum and maximum heights.

## Overlays and feedback

- Tooltips, dialogs, sheets from any edge, popovers, menus with submenus, context menus,
  notifications and confirmation questions.
- Callouts, skeletons, spinners and empty text.

## Data display

- Tables with formats, sorting, pages, row clicks and components in cells.
- Bar, line, area, pie, donut and scatter charts and sparklines, with several series and a
  legend.
- Stats, progress bars and progress rings.
- Timelines of events, month calendars with events on their days, and boards of cards in
  columns that a reader moves by dragging or with the keyboard.
- Tables edited in place, with fields bound to each row and rows added and removed.
- In a conversation, follow-up chips that send the reader's next request.
- Pagination, steps, breadcrumbs and trees that open, close and select.

## Behaviour

- Declarative actions for state, requests, notifications and opening links, moving the focus,
  scrolling an element into sight, and undo and redo of the reader's changes; and, from a press,
  copying to the clipboard, downloading and printing through the host and sending a message to
  the conversation.
- Lists the reader reorders by dragging or from the keyboard (`For reorder`).
- Click, change, submit, load, key, hover, focus and blur events, timers, and watchers that
  run actions when a value changes.
- A `saved` scope the host may keep for each viewer between visits.
- `If`, `Else` and `For`.
- Functions for math, text, lists, dates, times and formatting, and random numbers from a seed
  the host gives.

## Look and tools

- Design tokens only, in light and dark.
- Right-to-left layout for the app or a part of a view, a text scale from 50 to 300 percent,
  and reduced motion; list items fade in with the theme's motion tokens.
- An embedding API for a grid block or an editor block in another app: source in and out,
  theme, shared Tab order (`focus_into`) and Escape back to the app (`ViewEvent::Escaped`).
- A playground with live diagnostics and stream replay, and offscreen screenshots.
