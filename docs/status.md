# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-24 · The shared component library version

- `ui` takes the component library at `f086d9a`, the version the other apps use, which measures
  and wraps right-to-left text in reading order. The workspace patches the library's copy of the
  framework and its macros from the same commit, and `cargo xtask scratch-host` patches both
  from the checkout. A patch does not carry over to an app, so `docs/integration.md` now asks
  every app to add the stanza itself.
- The library's time picker now opens a single list of times by default; Views asks for the
  columns of hours and minutes it had, so `TimePicker` behaves as before. The field itself is
  restyled by the library (a clock glyph, a chevron to open it); screenshots checked.
- The name check (rule 5) lets through the workspace's `[patch.crates-io]` only when each entry
  takes the framework copy from the library's git source at the commit in `UI_REF`, written
  exactly as `{ git = "…", rev = "…" }`, and is not the library itself: cargo
  reads patches only in the workspace manifest. Any other patch is still reported.
- No other behaviour of Views changes; no new features.

## 2026-12-14 · The conversation tier, agent components and view actions

- `ui` takes the component library at `831eac8`, which aliases the framework in its extra
  components, and re-exports those components as `ui::extra` (`isonomic-ui-extra`, from the same
  commit). `docs/integration.md` and `cargo xtask scratch-host` patch both crates.
- The catalog has tiers (`docs/spec/catalog-tiers.md`). The conversation tier adds three agent
  components, `StepTrail`, `RecommendationCard` and `ResultCarousel`, drawn with the library's
  extra components in their writing state while their source arrives. No tier admits a gate:
  `gate-component` for the library's five gate tags and any tag about approval, permission or
  consent. New codes: `gate-component`, `outside-tier`, `view-action`.
- `Host::tier` says the tier; `ViewPane` validates and draws in it. The base guide is unchanged;
  `authoring_guide_in` and `tier_guide` add the conversation tier's section.
- A view of a conversation declares `actions` on `<View>`. `ConversationHost` forwards a
  declared `call` to the app's `Conversation` from a press of the reader only, once per press,
  with the declared values; everything else goes to the host it wraps. Requests carry the
  reader's act (`Request::act`). `ViewTools` checks views in the conversation tier.
- Deviations: the step trail's waiting and declined states, and its approve and decline
  handlers, are left out on purpose (a view never draws a gate); its live timer is not used.
  The carousel's tint and the card's icon are not offered (tokens only). Actions are declared in
  the view rather than in the tool input, so each stored version carries its own and no store
  changes.

## GUI tests for the web address and phone fields (14 December 2026)

`tests/shown_fields.rs` drives `TextField type="url"` and `type="tel"` in a hidden window:
typing fills each field and state, neither field hides its text, the line below follows both,
`onChange` runs once per typed character, and `reset()` puts back the declared text in state and in
the fields. Tests only; no library change.

## Tables, shared rows, hostile views, pictures and re-parses (13 December 2026)

Tables and lists at their edges, rows that share the pane and tabs kept in sight, hostile view
limits and corpus coverage, host pictures vetted and slots with a ratio, and full re-parses
counted by cause are in [status-v1-16.md](status-v1-16.md).

## Seeded rules, fields, dialogs, text, timers and charts (13 December 2026)

Seeded random-sequence rules, `Field` and the two-thumb slider, diagnostics and content rules,
dialog footers and collapsed notifications, empty text, streamed Markdown and `Kbd`, timer phase
and open targets, and charts at their edges are in [status-v1-15.md](status-v1-15.md).

## Limits, the playground, focus, selection, menus, form state and GUI tests (13 December 2026)

Every limit in `Limits`, playground arguments and replays, the focus when its button goes, a
selection through change, menus, form state in formulas and GUI tests for every component are in
[status-v1-14.md](status-v1-14.md).

## 2026-12-13 · The component library by its new address

- `crates/ui/Cargo.toml` takes `isonomic-ui` from `https://github.com/isonomic-org/isonomic-ui-kit`
  (the former address redirects there) at `ef4cf32`, a descendant of the former pin `8d32204`;
  `UI_REF` and `Cargo.lock` follow. The library's icon set did not change between the two, so
  the catalog's icon lists and the count in `style.rs` stay as they are.
- `docs/integration.md` gives the patch stanza for the new address, and the same stanza for
  the former one for an app in which any crate still names it: to cargo each address is a
  source of its own. `cargo xtask scratch-host` patches both and still finds one copy;
  `cargo xtask deps` checks the pin against the new address.

## 2026-12-13 · 1.0.0

- Every crate is at 1.0.0; `CHANGELOG.md` has its section, which keeps the host API of
  1.0.0-rc.6 and adds shared state pushed to viewers, `SyncedStore` and the url and tel text
  fields. The section for 1.0.0-rc.6 moved to `docs/changelog-1.0.0-rc.6.md`.
  `docs/integration.md` pins the tag `v1.0.0`, which is made on the merge commit.

## 2026-12-13 · The view tools and their store

- New headless crate `views-artifacts`: `view_create` and `view_update` as the contract
  defines them (`docs/artifact-contract.md`). `ViewTools::call` decodes a strict input, applies
  it, validates the result and stores it; `ToolResult` is the contract's result object, and
  `ViewTools::specs` the two tools' input schemas, with every string and list bounded.
- `ArtifactStore` is what a host implements to keep versions; `MemoryStore` keeps them in
  memory with ids `view_1`, `view_2`, … Every version is kept whole. Defaults: 16 views per
  conversation, 50 versions of each.
- Deviations from the contract: none in the shapes. The contract's example id `art_123` is
  only an example; ids are the store's to choose. Errors the contract did not name
  (`invalid_input`, `unknown_tool`, `unknown_artifact`, the caps, `conflict`, `unavailable`)
  are listed in it now.
- `cargo xtask deps` treats the crate as headless: same allow-list, same forbidden calls.

## 2026-12-13 · Shared state pushed to viewers, and copies kept in step (#9)

- `SharedStore` has `subscribe` and `unsubscribe`, with defaults that do nothing, so an
  existing store still compiles and is still read at the start of each frame. A listener hears
  a `Change` (path and version) on every change. `MemoryStore` tells its listeners.
- `ViewPane` subscribes on its first frame and unsubscribes when dropped. On a change it runs
  `Runtime::sync` in a task on the UI thread and asks for a frame only if the version moved,
  so another viewer's write redraws the pane with no polling and its own costs no extra frame.
  `Runtime::watch_shared` and `unwatch_shared` give the same to a host that drives a runtime
  itself.
- `SyncedStore`: a copy of `shared` kept in step with copies elsewhere, through the host only
  (`take_outgoing`, `receive`, `writes`); the headless crates still make no connection. The
  conflict rules are in `docs/spec/runtime-shared.md`: the greater stamp wins per path, a
  write to a path hides older writes under it, the starting record only fills, and a write
  heard twice changes nothing. Tests cover crossing writes, shuffled orders, a late copy, two
  runtimes, and two panes in windows that converge after crossing edits.
- Deviation: the issue's "store over the engine's document sync" is the host's side. The
  engine here gives the store and its rules, and the host carries the writes over its own
  channel. Saving shared state, and who may write it, stay with the host.
## 2026-12-13 · Web address and phone fields (#57)

- `TextField` takes `type="url"` and `type="tel"` besides `text`, `password`, `email` and
  `search`. Both tell the platform's autofill and assistive technology what the field holds
  (a URL field and a phone number field); the text is shown and stored as typed. As for
  `email`, a view that needs the shape checked writes the rule in `error`: a `Form` checks no
  shape for them.
- This closes parity step 4c: `RadioGroup` (options with descriptions, either direction, a
  field of a `Form`), the masked password with its show button, and the search field's icon
  and clear button were already built.
- New corpus view `contact-details` (search, url and tel fields and a horizontal
  `RadioGroup`), in both themes. The catalog digest (`docs/generated.sha256`) moved with the
  wider `type` list.

## 2026-12-10 · The demo's end-to-end run on every push to main

- Changed: the end-to-end run of the demo app (`ci-ui-qa`) runs on every push to main as well
  as nightly, by hand and on a pull request that changes it; a newer push to main replaces the
  run of the push before it, never a nightly or manual run.

## 2026-12-10 · A request refused as one too many is cancelled with the host

- Fixed: a request the host answered `Reply::Later` while `MAX_WAITING` others were waiting
  failed at once but was never told to the host, which kept a ticket nothing would settle. It
  now goes to `Host::cancel(ticket)`, as a cancelled or timed-out request does; the request
  still fails at once with "too many requests are waiting for an answer".

## 2026-12-10 · Smaller files, the frame budget and the stability promise in the docs

- The text fields and text areas moved from `widgets.rs` to `widgets/text.rs`, and the checks
  every scanned tree must pass, with their generated input, from `tests/scanner.rs` to
  `tests/scanner_support`; every file is under 20 KB again. No behaviour changed.
- The spec gives the default render budget, 50 ms, where it names `Limits::max_render_us`,
  and says the host sets it with `Limits::with_max_render_us`.
- README, "Stability": a component's accepted children, props and prop values may widen in a
  minor release, never narrow (`CHANGELOG.md`, Unreleased).

## 2026-12-10 · The macOS test run

- Fixed: the test that a text field's right-click menu reaches past an uncontained pane
  checked the window's pixels; on macOS the menu is the system's own and is not drawn there,
  so the test is skipped on macOS. The select-all test presses Cmd+A on
  macOS, as the view reads it there (it pressed Ctrl+A everywhere).

## 2026-12-10 · 1.0.0-rc.6

- Every crate is at 1.0.0-rc.6; `CHANGELOG.md` has its section, whose Breaking entries are
  the `Children` policy, `style::callout_colors` and the public API made safe to grow, each
  with code before and after. The section for 1.0.0-rc.5 moved to
  `docs/changelog-1.0.0-rc.5.md`. `docs/integration.md` pins the tag `v1.0.0-rc.6`.

## 2026-12-10 · Links by keyboard, copying table rows, select all, presses that keep the selection

- Added: a `Link` inside a sentence (or a heading or table cell) is a Tab stop in document
  order; Enter follows it as a press does (`onClick`, else the host opens `to`). The keyboard's
  focus ring is drawn around the link's text from the `ring` token.
- Added: copying a selection that takes in table cells puts a tab between the cells of a row
  (one per column passed over, so an empty cell keeps its place) and a line break between rows,
  the header first (a sortable column's header is a button and is left out) and the totals
  last. A selection that also takes in a `Markdown` body is
  copied as before, with line breaks only.
- Added: Cmd+A (macOS) or Ctrl+A while the view has the focus and no typing field does selects
  every selectable text the view drew; in a field it stays the field's select all, and under a contained dialog it does nothing. A `Markdown`
  body is not part of it. `ViewPane::select_all_text` does the same for a host.
- Fixed: a press on a `Button` cleared the text selection before the button acted; it now keeps
  it. Checkboxes, switches, tabs and other controls still clear it.
- Not done: `List` items outside `Markdown` that nest, a checklist variant and a start number.

## The public API, tables, overlays and layout (10 December 2026)

The public API made safe to grow, a search field in contained lists, table filter, keys and
totals, overlay focus and keys, and grid tracks, heights and `Stack` are in
[status-v1-13.md](status-v1-13.md).

## Inline tags, fields, patches and 1.0.0-rc.5 (9 December 2026)

Inline tags in more places, field rings, the text limit, names, segmented controls and
ratings, the runtime taking a change as patches, and 1.0.0-rc.5 are in
[status-v1-12.md](status-v1-12.md).

## Forms, cut frames, crossed bounds and moved cards (9 December 2026)

Form rules and submit, a cut frame that keeps its rows' state, crossed bounds, a disabled
`SegmentedControl`, charts whole at once, comments and moved cards are in
[status-v1-11.md](status-v1-11.md).

## Unfinished formulas and the text cursor (9 December 2026)

Unfinished formulas and lambda names, the text cursor over every text field and the hover and
pressed looks are in [status-v1-10.md](status-v1-10.md).

## Timers, requests, heading levels and click selection (9 December 2026)

Timers hidden between frames, requests that follow the newest of a name, heading levels and
word and block selection by clicks are in [status-v1-9.md](status-v1-9.md).

## Edits that merge state, playground checks, form control names, 1.0.0-rc.4 (9 December 2026)

Edits that merge state at every depth, the playground and tool checks, every form control
named on its own node and 1.0.0-rc.4 are in [status-v1-8.md](status-v1-8.md).

## Popups inside the pane, icon labels and list icons (9 December 2026)

Popups that stay inside the pane, icon and slot labels read out, list icons and table default
columns are in [status-v1-7.md](status-v1-7.md).

## Form controls, layout, menus and Markdown through the host (9 December 2026)

Form control steps and changes, every palette name and class kind in the corpus, view files
on Windows, end-to-end runs, layout containers, menus through branches and Markdown links and
pictures through the host are in [status-v1-6.md](status-v1-6.md).

## The edges of 9 December 2026 and 1.0.0-rc.3

Function and clock edges, state size limits, diagnostics that wait for a streaming node, the
component library from git, formula, state, host, timer, catalog and markup edges and
1.0.0-rc.3 are in [status-v1-5.md](status-v1-5.md).

## The first fixes of 9 December 2026 and 1.0.0-rc.2

No panics in sorting and date arithmetic, markup and edit edge cases, number formats and
rounding, action paths and the text limit, tests of catalog validation, keyed siblings as
fixed points and 1.0.0-rc.2 are in [status-v1-4.md](status-v1-4.md).

## The demo app's end-to-end run, stress tests, request ends (8 December 2026)

The end-to-end checks of the demo app and their fixes, the stress and integration tests,
requests that cancel and time out, the source cut while streaming, negative `slice`
positions, the accordion's border, argument counts and menu items in the schema are in
[status-v1-3.md](status-v1-3.md).

## Formula chains, key presses and tests of the built surface (8 December 2026)

Long formula chains, crossed bounds, streamed props and accessible names, key presses with
hover and focus, and the tests for the built surface are in [status-v1-2.md](status-v1-2.md).

## Charts, value formats, layout and the host API (8 December 2026)

Charts with several series, sparklines, value formats and a progress ring, `Stack` and grid
layout, and the host API with the demo app and 1.0.0-rc.1 are in
[status-v1-1.md](status-v1-1.md).

## Tables, a palette color and days with a time (7 December 2026)

Tables a reader sorts and pages, `ColorPicker` palette colors, `CodeInput`, `MonthPicker`
and days with a time of day are in [status-forms-3.md](status-forms-3.md).

## Form controls, second part (6 and 7 December 2026)

`Form` with one submit, a reset and rules, select several and the combobox, and time of
day, a range of days and typed tags are in [status-forms-2.md](status-forms-2.md).

## Form controls, first part (4 December 2026)

Radio groups, ratings, field types, help on every control, the cursor audit, `Else`, four
text functions and that day's review fixes are in [status-forms-1.md](status-forms-1.md).

## Parity steps 2 to 4, first parts (29 November 2026)

Pending and error state of requests, `onLoad` and Enter to submit, `today()`, `now()` and
timers, and help text, the required mark and error text on fields are in
[status-parity-3.md](status-parity-3.md).

## Parity step 2 (29 November 2026)

Notify and confirm, `Dialog`, `Popover` and `Menu`, Markdown in the text selection and the
library pin of that day are in [status-parity-2.md](status-parity-2.md).

## Parity step 1 and the takeover (25 to 29 November 2026)

Line clamp, text selection, images, inline text, the gap list, the full icon set, `Slot` and
the takeover entries are in [status-parity-1.md](status-parity-1.md).

## Milestone 1 (14 and 15 November 2026)

The build log of those two days (the shared CI workflow, UI tests on the main thread,
incremental streaming, the move to Isonomic UI) is in
[status-milestone-1.md](status-milestone-1.md).

## Milestone 0 (14 November 2026)

The entries for Milestone 0, with their deviations, are in
[status-milestone-0.md](status-milestone-0.md).
