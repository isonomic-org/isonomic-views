# Progress

A successor session can resume from this file alone.

## Where things stand (8 December 2026)

Milestones 0 and 1 are merged. The build log, with every deviation, is docs/status.md
(Milestone 0 in docs/status-milestone-0.md, Milestone 1 in docs/status-milestone-1.md, parity
steps 1 and 2 in docs/status-parity-1.md and docs/status-parity-2.md, the entries of
29 November for steps 2 to 4 in docs/status-parity-3.md, those of 4 December in
docs/status-forms-1.md, those of 6 and 7 December in docs/status-forms-2.md and the
remaining ones of 7 December in docs/status-forms-3.md, the first ones of 8 December in
docs/status-v1-1.md, the next ones in docs/status-v1-2.md and the last ones in
docs/status-v1-3.md, the first ones of 9 December in docs/status-v1-4.md, the next ones
in docs/status-v1-5.md, the middle ones in docs/status-v1-6.md, the next ones in
docs/status-v1-7.md, docs/status-v1-8.md, docs/status-v1-9.md, docs/status-v1-10.md, docs/status-v1-11.md and docs/status-v1-12.md). When docs/status.md nears 20 KB, move its oldest entries into a file of their own and leave a pointer, as those
files do.

| Step | Issue | State |
| --- | --- | --- |
| Milestone 0 (eight pull requests, #1 to #7 and #11) | | merged |
| Switch `ui` from gpui-kit to isonomic-ui | #12 | merged (#14) |
| Incremental re-parse while streaming | #8 | merged (#15) |
| UI tests on the main thread, shared CI | #18 | merged (#17, #13), closed |
| Licence, public repository, local CI copy | | merged (#20, #21) |
| Slot: content the host draws | #23 | merged (#26), closed |
| Catalog icons: the library's whole set | | merged (#28) |
| Gap list against HTML blocks (docs/parity.md) | | merged (#29) |
| Parity 1a: inline text (bold, italic, code, links in a sentence) | #30 | merged (#31) |
| Parity 1b: images | #32 | merged (#33) |
| Parity 1c: select and copy text | #34 | merged (#35) |
| Parity 1d: clamp text to a number of lines | #36 | merged (#37) |
| Parity 2a: notify and confirm actions | #38 | merged (#39) |
| Markdown joins the text selection; library pin moved | | merged (#40) |
| Parity 2b: Dialog bound to state | #41 | merged (#42) |
| Parity 2c: Popover and Menu | #43 | merged (#44) |
| Component library pin 5c64ff5 | #45 | merged (#46) |
| Parity 2d: pending and error state of requests | #47 | merged (#48) |
| Parity 3a: actions when a view is first shown, Enter to submit | #49 | merged (#50) |
| Parity 3b: today(), now() and timers | #51 | merged (#52) |
| Parity 4a: help text, required mark and error text on fields | #53 | merged (#54) |
| Parity 4c: `RadioGroup`, `Rating`, `TextField type`, help on every control | | branch feat/feature-complete-push-1, not pushed |
| Cursor audit, `Else`, `indexOf`/`padStart`/`padEnd`/`repeat` (FEATURES.md 93, 81, 88) | | same branch, not pushed |
| Review fixes: password mask after a row returns, `Rating max="NaN"`, pad sizes, radio IDs | | same branch, not pushed |
| Parity 4b: `Form` with one submit, a reset and rules | #55 | merged (#100) |
| `Select multiple` and `Combobox` (FEATURES.md 49) | | merged (#101) |
| `TimePicker`, `DatePicker range`, `TagInput` (FEATURES.md 49, 50) | | merged (#102) |
| `MonthPicker`, `DatePicker time`, limits checked by the validator (FEATURES.md 50) | | merged (#103) |
| `ColorPicker`, `CodeInput` (FEATURES.md 51); a broken time is no moment | | merged (#105) |
| `Table` sort, pages, row click and `Column` cells (FEATURES.md 70) | | merged (#104) |
| Charts: several series, stacked, donut, scatter, legend (FEATURES.md 72); table page and row IDs | | merged (#107) |
| Sparklines, value formats, `ProgressRing`, null `Stat` and `Progress` (FEATURES.md 71 to 73) | | merged (#108) |
| Layout: `Stack`, responsive prefixes, grid tracks, sideways and capped scroll (FEATURES.md 54 to 58) | | merged (#109) |
| Ready to embed: host API, `docs/integration.md`, `examples/host-demo`, 1.0.0-rc.1 | | merged (#110) |
| Tests for the built surface; CR LF and byte-order mark; rules 5 and 6 as tests | | merged (#111) |
| Key presses, hover and focus events (FEATURES.md 82); an empty color list reported | | merged (#106) |
| Long formula chains, crossed slider bounds, streamed accordion and placeholder, accessible names | #123 to #127 | merged (#131) |
| End-to-end checks of the demo app (`tests/e2e.rs`, `qa/e2e/`, `views-qa.yml`) | #114 to #121 | merged (#122) |
| Fixes from the demo app's end-to-end run: Tab, scrolling, element budget, Stat text, long lists, double press, toasts | #114 to #121 | merged (#132) |
| Stress and integration tests | | merged (#130) |
| Request cancel and timeout, source cut while streaming, `duplicate-key`, hermetic test check | | merged (#113) |
| `slice` counts negative positions from the end; an `Accordion`'s rounded border drawn whole | #128, #129 | merged (#133) |
| Argument counts with null data, the sum of nothing, menu items in the schema, long wrong names | #93, #95 to #97 | merged (#134) |
| No panics in `sortBy` and date arithmetic; dates kept in years 0001 to 9999 | #60, #69, #76, #79 | merged (#136) |
| Markup and edit edge cases: no-break spaces, self-closing tags past the depth limit, wrongly closed expressions, cut tag spans, many attributes, overlapping finds, open elements' IDs, unknown IDs in patches | #61, #63, #65, #67, #70, #71, #73, #78 | merged (#139) |
| Number formats and `round` agree on halves; `compact` units and infinity; `num`, `min`/`max`/`avg` with nulls, `merge` errors, finite number props | #62, #64, #66, #83, #85, #86, #88 to #90 | merged (#137) |
| Whole-scope and missing-item writes refused, loop names shadow scopes for writes, action syntax diagnostics, text limit kept by functions that build text, strict `YYYY-MM-DD`, skeleton lines, plain class numbers | #68, #72, #74, #77, #81, #82, #87, #91 | merged (#138) |
| Tests of catalog validation at its edges; `Table`'s and `Column`'s own `key` in the schema | #98 | merged (#98) |
| Keyed siblings as fixed points when children are matched in order | #140 | merged (#142) |
| 1.0.0-rc.2: version, changelog section, how to pin a release | | merged (#143) |
| Function and clock edges: characters, edge inputs, `isEmail`, truthiness, date edges, the clock set back or given late | | merged (#144) |
| State size limits; writes through scalars, odd action arguments and failed requests defined | — | merged (#145) |
| Diagnostics wait for a streaming node, a cap per code, line and column, a published list of codes, well-formed spans; maps, players and embeds as `Slot` in the guide | | merged (#146) |
| The component library from git; an app's one patch, checked by a scratch app | | merged (#147) |
| Function and clock edges: characters, edge inputs, `isEmail`, truthiness, date edges, the clock set back or given late | | merged (#149) |
| Formula language and function edges: literals, names, index access, equality, arithmetic, cut input, `clamp`, `coalesce` and the rounding functions | | merged (#149) |
| State, host, timer and catalog edges: timer props as text, pauses, one-shot places, `$clock`, lasting data denials, dialog grants, failing requests, node limit once, short-name hints | | merged (#148) |
| Markup values, comments in text, patches that replay in order, checked JSON maps | | merged (#150) |
| 1.0.0-rc.3: version, changelog section, the integration guide pins the tag | | merged (#151) |
| Form controls: number steps, decimal slider values, `onChange` only on a change, tests of their props | | merged (#153) |
| Every palette name, height word and class kind used by the corpus; spacing, size, flex, `items-*`, `justify-*` and grid classes measured as drawn; `xtask deps` holds that only `style.rs` reads the theme | | merged (#152) |
| Layout containers: natural-size buttons, accordion keys, tabs `onChange` on a change, grid `cols` range, view title | | merged (#154) |
| Markdown links open through `Host::open` and its pictures come from `Host::image` by name; a refused `Link to` warns like a refused `open` | | merged (#158) |
| Overlay and feedback props: what a `Menu` holds through `If`, `Else` and `For`; an icon and colours per `Callout` tone; no tooltip for an empty text; tests of popover, spinner and menu props | | merged (#156) |
| `Icon label` and `Slot label` are accessible names; a denied slot's notice names it; an icon name from an expression outside the set is a `bad-value` warning | | merged (#161) |
| `List` record icons drawn; table default columns and `percent` and `date` formats specified and tested | | merged (#160) |
| Popups inside the pane by default (`Host::contain_overlays`): popovers, menus, tooltips, lists, calendars, dialogs, questions and notifications, with keys and focus | | merged (#159) |
| 1.0.0-rc.4: version, changelog section, the integration guide pins the tag | | merged (#162) |
| Every form control named on its own node (component library pin moved forward) | | merged (#163) |
| Playground tests (diagnostics list, examples, replay pace, clock in UTC); `report` in the required checks; digests of the generated guide checked | | merged (#164) |
| Edits merge state at every depth; row binds follow their key; one row write re-evaluates one row; `bad-bind` for loop positions and computed-list items; `shadowed-name` | | merged (#165) |
| Timers hidden between frames stop at once; due timers in document order; constant `Timer every` checked | | merged (#166) |
| Requests: an answer at once that cannot be stored fails; the `request` scope follows the newest request of a name and recomputes only its readers | | merged (#167) |
| `Heading level` checked and drawn at the nearest of its four levels; `Markdown` honours `select-none` | | merged (#169) |
| Word, block and shift-click selection tested; `truncate` tested, and cut after its one line with `lines` | | merged (#170) |
| Text cursor over every text field (`CodeInput` fixed); hover and pressed looks of the controls and of a sentence link tested | | merged (#171) |
| Unfinished formulas reported once their node is complete; lambda parameters named like a scope warned; hints offer parameters and `event` | | merged (#172) |
| A comment between expressions or inline tags adds no space; identical siblings that moved keep their IDs as moves | | merged (#173) |
| Crossed computed bounds told while drawn; `SegmentedControl disabled`; charts whole in their first frame | | merged (#174) |
| A cut frame keeps the state of skipped rows and warns where it was cut; `xtask deps` checks that only `ui` names the library | | merged (#175) |
| Forms: pattern rule, own words for a rule, values as the submit event, pending submit, shared reset, lines on leave, focus on the first wrong field | | merged (#176) |
| 1.0.0-rc.5: version, changelog section, the integration guide pins the tag | | merged (#177) |
| The runtime takes a change as patches (`Runtime::apply`): a streamed chunk costs in proportion to its patches, not to the view | | merged (#178) |
| Fields: the danger ring on number fields, selects and date pickers; the text limit on what a field or an action stores; labels name every control kind; a segmented control on no option; rating keys and odd values | | merged (#180) |
| Inline tags in a callout, list items, table columns, a card's `Title` and a stat's `Label`; style tags in badges and buttons | | merged (#179) |
| Public API before 1.0: growable enums and host-built structs `#[non_exhaustive]`, setters and constructors in place of struct literals, test hooks hidden; README "Stability" | | merged (#181) |
| Search field in the contained `Combobox` list; unknown `List` item icons warned; touch tested through the window's gesture recognition; alt text for a refused Markdown picture | | merged (#182) |
| `Table`: filter by text, rows by keyboard, a totals row, a header that stays over scrolling rows (`height`), dotted keys, data edges and wide tables stated | | merged (#183) |
| Overlay focus and keys: tooltips on keyboard focus, wrapped and hidden by Escape or a press; focus into and back out of dialogs; dialog and popover edges; menu letters, Home, End and Space; Tab order kept across streaming and edits | | merged (#184) |
| Layout: a `max-h-*` container scrolls; `Grid tracks` with `cols`, `min` or spans warned; grid tracks, heights and `Stack` specified | | merged (#185) |
| Links in a sentence by keyboard with a focus ring; table rows copied with tabs; select all; a button press keeps the selection | | merged (#186) |
| 1.0.0-rc.6: version, changelog section, the integration guide pins the tag | | merged (#187) |
| Files under 20 KB (text fields, scanner checks); the default frame budget, 50 ms, in the spec; README "Stability": accepted children, props and values only widen | | merged (#190) |
| A request refused as one too many is cancelled with the host | #168 | merged (#191) |
| The demo's end-to-end run on every push to main (pushes replace only earlier pushes) | | merged (#189) |
| Shared state pushed to viewers | #9 | on hold until the engine has a shared-state store |

## Open tasks, in order

0. Embedding in the apps (from 9 December 2026): the host surface is `docs/integration.md`,
   versioned 1.0.0-rc.1 (`CHANGELOG.md`). Keep it small and documented; a change to it goes
   in the changelog. `examples/host-demo` and its smoke test must keep passing.
   Its end-to-end cases (`qa/e2e/README.md`) all run: the five that waited on #114, #115,
   #116, #118 and #119 run by default since those were fixed (#132). `ci-ui-qa.yml` runs them
   on every push to main and nightly on Linux and Windows.
1. Done 29 November: macOS green on a manual run; `UI_REF` at isonomic-ui `881f9dc`
   (moved to `a209149` and then `5c64ff5` later that day for text selection, Linux checks only); the
   catalog's icons widened to the library's whole set (2,380 names, see status.md). When
   `UI_REF` moves and the library's icon set changed, a test in `style.rs` fails: bring
   `views-catalog/src/icons/*.txt` up to date (file names of the library's icons, in byte
   order, without brand and product marks) and correct the count in that test.
2. #23, host slot component: merged as `Slot` (#26) and linked on the issue.
3. CI cleanup, optional: both repositories are public, so the sibling checkout no longer needs
   the `UI_DEPLOY_KEY` secret. The workflow copy stays identical to the SDK's, so change it
   there first. Deleting the secret or the deploy key is Omar's call.
4. #9 when the engine has a shared-state store.
5. The 2,000-node view draws in 24.2 ms on the software renderer. Measure on a real Mac (the
   test machine is a 2020 Intel MacBook Pro) before optimizing.
6. Parity with HTML blocks: work down "Order of work" in docs/parity.md, one issue per step
   or part of a step. FEATURES.md is the checklist of all of it.
   - Step 1, everyday content, is done: inline spans in `Text`, `Image`, text selection
     and line clamp (#30, #32, #34, #36).
   - Step 2, overlays and feedback, is done: `notify` and `confirm` (#38), `Dialog` (#41),
     `Popover` and `Menu` (#43), pending and error state of `query` and `call` (#47).
   - Step 3 is done: `onLoad`, Enter and timers (#49, #51), and `onKey` with `keys`,
     `onHover`, `onFocus` and `onBlur`.
   - Step 4: 4a (#53), `RadioGroup`, `Rating` and field types, `Form` with rules (4b,
     #55), multi-select and combobox, the tag input (FEATURES.md 49), and the time, range,
     date-with-time and month pickers (FEATURES.md 50), the color picker and the one-time
     code (FEATURES.md 51) are done. Next is the invalid ring on number, select, date,
     color and code fields (FEATURES.md 48), which needs an invalid state in the library
     first; until then, the file through the host (FEATURES.md 52).
   - Step 5: table sorting, paging, row clicks and cells (#104) and charts with several
     series, stacked, donut, scatter and a legend (FEATURES.md 72) are done, and so are
     sparklines, value formats and the progress ring. A value under the pointer on
     charts drawn on the canvas, keyboard focus and a label on sortable table headers
     remain.
   - Step 6, layout: responsive prefixes, grid tracks and spans, `Stack`, sideways and
     capped scroll areas and a `Sticky` header are done, and a `Table` keeps its header over
     its scrolling rows with `height`. A table header that sticks inside an author's
     `ScrollArea`, a pinned end while streaming, scrolling to an item, dense grids and `Split` remain.
   - Step 7's interaction-state audit is done (`tests/cursors.rs`) and step 8's `else` is
     done (`Else`).

## Working rules from Omar

- Merge your own pull requests once every check is green. A change to a shared contract (the
  session event schema once frozen, the SDK wire interface, org-wide CI) gets the label
  `needs-master` and waits for the master session.
- Before each new task, handle open issues labelled `master` first.
- Don't block on Omar. Escalate only purchases, secrets, GitHub re-confirmation and
  irreversible deletions.
- Commit as Omar Qadmiri <omar@isonomic.com>. Commits, pull requests, issues and code carry no
  tool attribution, and no other product, repository or account name.
- One task per branch and pull request; update docs/status.md (newest first) and this file at
  each issue boundary.

## Decisions (do not reopen)

- Isonomic UI is a git dependency at the commit in `UI_REF` (it was a path dependency on a
  sibling checkout until 9 December), so an app takes Views from git and patches the library's
  git source once. Only the `ui` crate names it; inside views-gpui only `style.rs` reads the
  theme or names icons. Move `UI_REF`, the rev in `crates/ui/Cargo.toml` and `Cargo.lock`
  together.
- `Cargo.lock` is committed and exempt from the 20 KB rule.
- Host and SharedStore: the engine side (grants, persistence, push) belongs to the Desktop
  engine; binding artifacts to the SDK belongs to Chat. Grants are per artifact, start empty,
  are always shown to the user, and are decided and stored by the engine, never by the
  artifact. Keep the fixture host for tests.
- Streaming and a full re-parse give identical maps and patches; the property tests guard it.
- macOS CI runs on manual dispatch only. Licence GPL-3.0-or-later.
- Changes to the contract in docs/artifact-contract.md are agreed with the Chat project first.
- Public API (README, "Stability"): every public enum that may grow is `#[non_exhaustive]`,
  and so is every public struct with public fields that may gain one; a struct a host builds
  has `Default` or a constructor and `with_*` setters. A new type follows the same rule; a
  closed enum (two states, a fixed operator set) stays exhaustive. Hooks for tests and the
  report are `#[doc(hidden)]`.

## CI

- `.github/workflows/ci.yml` calls this repository's `rust-ci.yml` (kept identical to the
  SDK's) with `ui: true`, which checks isonomic-ui out next to the repository at `UI_REF`,
  plus `linux-gui-libs`, `mesa-vulkan-drivers`, `xtask: deps screenshots` and the screenshots
  as an artifact. Toolchain 1.98.
- Required checks: `rust / fmt, clippy, test (ubuntu-latest)` and `rust / file sizes and
  names`, plus macOS when dispatched.
- The workflow does not pass `--locked`; `cargo xtask` does.

## Environment notes

- Any sandbox with GitHub access can clone both repositories over HTTPS (README).
- Rendering on Linux: `mesa-vulkan-drivers libvulkan-dev libxkbcommon-dev
  libxkbcommon-x11-dev libwayland-dev libxcb1-dev libx11-xcb-dev libasound2-dev
  libfontconfig-dev libfreetype-dev libssl-dev`.
- The GitHub connector can't read check runs or write `.github/workflows/*`, and fails on files
  over about 25 KB; push those with git. Jobs that fail with no steps usually mean an Actions
  billing limit: read the job annotations.
