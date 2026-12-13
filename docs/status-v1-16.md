# Status: 13 December 2026, tables, shared rows, hostile views, pictures and re-parses

Entries of 13 December 2026 after 1.0.0: tables and lists at their edges, rows that share the
pane and tabs kept in sight, hostile view limits and corpus coverage, host pictures vetted and
slots with a ratio, and full re-parses counted by cause, newest first, moved out of
[status.md](status.md) to keep both under 20 KB.

## 2026-12-13 · Count full re-parses by cause and warn on unkeyed loops over worked-out lists (#213)

- **Re-parse counts by cause.** `Artifact::reparse_counts()` returns `ReparseCounts { fallbacks,
  edits, resends }`.
  - `fallbacks`: a step that only added text but met a parser state the streaming path does not
    expect.
  - `edits`: a successful `apply_edits`.
  - `resends`: a `replace_source` that does not only grow.
  - The three add up to `full_reparses()`, which keeps its meaning. A failed edit counts
    nothing.
  - `Artifact::fallbacks()` reads the first count alone.
  - `cargo xtask report` now prints the fallbacks of its stream.
- **`unkeyed-list` warning.** It fires on a `For` with no `key` when both of these hold:
  - its `each` is worked out by an expression (`sortBy`, `filter`, a condition), not a stored
    path or a literal list;
  - its rows hold state of their own: an input with no `bind` (buttons, menus and forms do not
    count), `Tabs`, `Accordion` or `Dialog`.
  - The hint names `key={<as>.id}`. The corpus views stay clean.
- **Teaching `key`.** The guide has a `<For ... key={r.id}>` line, and the `For` entry's doc
  says what `key` keeps.
- **Specs.** `docs/spec/ir.md` covers the counts and the new code; `docs/spec/catalog.md` covers
  the warning.

## 2026-12-13 · Vet host pictures, ask again for refused ones, and give slots a ratio (#211)

- **Hostile pictures.** Before any decoder sees the host's bytes, the runtime reads the size in
  the header (PNG, GIF, BMP, WebP, JPEG). A picture over `MAX_IMAGE_PIXELS` (16 million) is
  refused. A GIF without its trailer, or a WebP shorter than its RIFF size, is refused too. Both
  get the new `limit-image` warning, and the placeholder takes their place. An SVG keeps only
  what its own bytes hold: outside `href`s and `@import`s are taken out, and data URLs still
  draw. The 8 MB byte cap still reports `host-denied`, as before.
- **Asking again.** `ViewPane::retry_images` (and `Runtime::forget_refused_images`) forgets only
  the names the host denied or failed to give. Granted pictures are kept and are not asked for
  again. Pictures refused by a limit stay refused.
- **Slot ratio.** `Slot` takes `ratio` with the same values as `Image`. While the content is not
  ready, the skeleton holds that share of the width, so a video, a map or an embedded page keeps
  its box before and after it comes. Giving `ratio` and `height` together on an `Image` or a
  `Slot` is an `ignored-prop` warning.
- **Media is a Slot.** The `Slot` entry in the catalog and guide now names video, audio, maps
  and embedded documents, with a `ratio="16/9"` example. `corpus/meeting-notes.view` shows a
  ratio slot.
- **Width.** A picture is never wider than its column, even when its width class is wider.

## 2026-12-13 · Hostile view limits, link text check, two corpus views per component, shot compare and frame rate (#210)

- **Flood limits.** Lists nobody pressed (`onLoad`, `onTick`) show at most
  `MAX_UNASKED_NOTICES_PER_MINUTE` (12) notices and start at most
  `MAX_UNASKED_QUERIES_PER_MINUTE` (60) queries in a minute of host time. Past that the action
  is a refused host request with an `action` warning; a refused query drops the rest of its
  list, as a failed query does. Lists the reader started are not counted. In
  `docs/spec/runtime.md` and `SECURITY.md`.
- **Link text.** A `Link` whose words read as a web address naming another site than its literal
  `to` opens is a `bad-value` warning (`docs.example.test` opening `https://elsewhere.test`).
  Plain words and the same site are left alone.
- **Corpus.** New views `team-preferences` (tabs, a short color picker, a full tag input, a
  disabled time picker, a ten-star rating, a sticky header in a scroll area, a stack, key caps,
  a title and a stat label) and `device-pairing` (a combobox with a disabled option and an
  error, a disabled four-digit code, a danger progress ring, a slot, a dialog, a paused timer,
  underline and strike). Every component is now in at least two views, and a test holds it.
- **Shot compare.** `baseline::compare(base, shot, &Tolerance)` (headless feature): a channel
  may move by `per_pixel`; with `skip_edges` a pixel whose new colour lies within the colours of
  the eight around it in the other shot, on an edge, is anti-aliasing and not a change. `STRICT`
  and `SAME_SETUP` are given. `headless::missing_fonts` names a theme font the text system
  lacks, and `views-shots` stops on one instead of falling back. The clock was already fixed
  (`fixtures::SAMPLE_TIME`); a test now holds it.
- **Frame rate.** `views-report` draws 30 frames while every card's state changes, for the
  500-node and the 2,000-node view, and prints the median and worst frame and the frames a
  second against 60. It informs only, like the other timings: here it runs on the software
  renderer.

## 2026-12-13 · Rows that share the pane, tabs kept in sight, scroll keys and wheel hand-on (#214)

- Rows: in a `Row` every child may shrink below its content width (unless it says `shrink-0`),
  so a row that does not wrap never draws past its pane. `flex-1` implies `min-w-0`, so a long
  unbroken word leaves the button beside it its natural size. `h-full` with no parent of fixed
  height is as tall as its content, and a class given twice takes the last value (both already
  held; now specified and tested).
- Tabs: the tab bar is held to its box and scrolls sideways; the selected tab is scrolled into
  sight on the first frame and whenever the selection changes. Unbound, the reader's tab is kept
  by its node, so a tab added before it leaves it shown, and when it is removed the tab now in
  its place shows. Two tabs with the same written value are a `duplicate-key` warning on the
  later one. What is inside a hidden tab keeps no state.
- Tabs from the keyboard: the arrows, Home, End and Enter, and Tab on into the panel, are tested
  through the view.
- `ScrollArea` (scrolling down): Page Down and Page Up move it by 90% of its height, Home and
  End to its ends, while the focus is inside and no typing field has it. The wheel over an area
  that can still move moves only it; at its end the wheel and the keys go on to the area or pane
  around it.
- Catalog: the `Tab value` doc asks for one value per tab; digest regenerated. `duplicate-key`
  description extended.
- Spec: `renderer-layout.md` (rows, tabs, new "Scrolling" section), `ir.md`. New corpus view
  `release-notes-tabs`.

## 2026-12-13 · Tables and lists at their edges: sideways scroll, cut lines, loop warnings (#212)

- Table width: each column keeps a least width (80 px), and a table wider than its box scrolls
  sideways. Header, rows and totals move together.
- Long tables: rows past the list limit are cut, and a line under the table says "only the first
  N rows are shown". The warning's hint says to page the rows with `pageSize`, or show them in a
  grid the host draws through a `<Slot>`. A `rows` value over the expression list limit gets the
  same hint.
- Loops: `each` on a `For`, or a table's `rows`, that is a value other than a list or null warns
  with `bad-value` ("a number is not a list; nothing is repeated") and draws the empty state.
- Cells: NaN is a blank cell, a record reads "k: v, ..." and a list reads its items joined by ",
  ". An empty `columns` list falls back to the default columns.
- Ordered lists: numbers sit in a right-aligned gutter as wide as the largest number, in tabular
  figures, so item text lines up past 9 and 99. Items past `max` are cut with a line.
- Authoring guide: rules for `For`/`each`, several screens (Tabs or an If/Else chain), and the
  table row limit. Digest regenerated.
- Spec: `renderer-tables.md` and `runtime.md`. New corpus view `pages-by-state`.

- Tables: least column width with sideways scroll, a cut line past the list limit with a paging
  hint, and plain text for NaN, records and lists in cells.
- Loops over a value that is not a list warn. Ordered lists align their numbers.
