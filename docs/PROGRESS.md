# Progress

A successor session can resume from this file alone.

## Where things stand (14 December 2026)

Version 1.0.0 is released (tag `v1.0.0`), and the work after it is merged. Milestones 0 and 1 are merged. The build log, with every deviation, is docs/status.md;
its older entries are in the `docs/status-*.md` files (milestones, parity steps, forms and the
1.0 run), each named for its stretch and listed at the end of docs/status.md. When
docs/status.md nears 20 KB, move its oldest entries into a file of their own and leave a
pointer, as those files do.

| Step | Issue | State |
| --- | --- | --- |
| Steps from Milestone 0 to 1.0.0-rc.6 | | merged; see [PROGRESS-steps-1.md](PROGRESS-steps-1.md) |
| Files under 20 KB (text fields, scanner checks); the default frame budget, 50 ms, in the spec; README "Stability": accepted children, props and values only widen | | merged (#190) |
| A request refused as one too many is cancelled with the host | #168 | merged (#191) |
| The demo's end-to-end run on every push to main (pushes replace only earlier pushes) | | merged (#189) |
| `TextField type="url"` and `type="tel"`, closing parity 4c | #57 | merged (#192) |
| Shared state pushed to viewers: change notices, `SyncedStore` with conflict rules | #9 | merged (#193) |
| The view tools (`view_create`, `view_update`) and their store, crate `views-artifacts` | | merged (#205) |
| 1.0.0: version, changelog section, the integration guide pins the tag | | merged (#204); tag `v1.0.0` on its merge commit |
| The component library by its new address (`isonomic-ui-kit`) | | merged (#215) |
| Every limit in `Limits`, rate caps over host time, typed limit kinds | | merged (#195) |
| Playground arguments, typing during a replay, the host path in the report | | merged (#200) |
| The focus moves on when its button goes | | merged (#201) |
| A selection follows the view as it changes | | merged (#209) |
| Menus: submenus, key hints, radio items, a context menu, disabled items | | merged (#196) |
| Form state in formulas, a partly checked checkbox, form controls at their edges | | merged (#197) |
| GUI tests drive every catalog component and action (QA step 1) | | merged (#216) |
| The conversation tier: agent components, no gates, view actions forwarded from a press; the library at `831eac8` with `ui::extra` | | merged (#220) |
| GUI tests for the web address and phone fields (QA step 1, rest) | | merged (#219) |
| The library at `f086d9a`, the shared version, with its framework copy patched in | | in review |
| Seeded random-sequence rules, run nightly (QA step 2) | | merged (#217) |
| `Field`, and a slider with two thumbs, marks and a hidden value | | merged (#202) |
| Diagnostics, content rules, a short guide, the guide as a required check | | merged (#198) |
| Dialog footers, repeated notifications collapse, danger questions start on Cancel | | merged (#199) |
| Empty text, streamed Markdown without raw syntax, `Kbd` keystrokes | | merged (#206) |
| Timer phase, open target kinds, composing Enter, finished streams, layer and tidy checks | | merged (#207) |
| Charts at their edges, legend toggles, values under the pointer, checked tone words | | merged (#208) |
| Tables and lists at their edges: sideways scroll, cut lines, loop warnings | | merged (#212) |
| Rows that share the pane, tabs kept in sight, scroll keys and wheel hand-on | | merged (#214) |
| Hostile view limits, link text check, corpus views per component, shot compare | | merged (#210) |
| Host pictures vetted, refused ones asked again, slots with a ratio | | merged (#211) |
| Full re-parses counted by cause, unkeyed loops over worked-out lists warned | | merged (#213) |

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
4. #9 is done on the engine side here (`docs/spec/runtime-shared.md`); the app carries writes.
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
     sparklines, value formats and the progress ring, and a value under the pointer on
     charts drawn on the canvas (#208). Keyboard focus and a label on sortable table headers
     remain.
   - Step 6, layout: responsive prefixes, grid tracks and spans, `Stack`, sideways and
     capped scroll areas and a `Sticky` header are done, and a `Table` keeps its header over
     its scrolling rows with `height`. A table header that sticks inside an author's
     `ScrollArea`, a pinned end while streaming, scrolling to an item, dense grids and `Split` remain.
   - Step 7's interaction-state audit is done (`tests/cursors.rs`) and step 8's `else` is
     done (`Else`).
7. After 1.0.0, what waits on the component library: over the window, a disabled menu
   item marked disabled, menu Home, End and Space, and a pointer press on a tab that moves the
   focus; held Enter as its own input event; avatar initials; contrast of the third and
   fourth chart colors; motion that follows reduced motion inside the library's own parts.
8. QA plan after 1.0.0: step 1 (GUI tests for every component, #216) and step 2 (seeded
   rules run nightly, #217) are merged; step 3, headless reference screenshots and
   AccessKit roles for every component, is next.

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
