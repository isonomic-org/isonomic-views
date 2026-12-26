# Changelog

All notable changes to Isonomic Views. Versions follow semantic versioning; every crate in the
workspace shares one version.

## Unreleased

- Templates: `<Define name="…" params="…">` directly inside `<View>` declares one, and an
  element named like it uses it; the builder puts the template's content there with the
  parameters filled in, and `<Children />` stands for the use's children
  (`docs/spec/ir.md#templates`). New codes `define-name`, `define-param` and
  `define-recursive`. A source with a template is re-parsed in full while it streams.
  `views_expr::rename_free` replaces the free names of a formula.
- Mixed output: `views_markup::Envelope` finds views in a streaming reply of prose and views,
  with `Piece`, `split_message` and `views_in` (`docs/spec/mixed-output.md`).
- Repairs: `views_catalog::repair` makes the safe repairs to a finished source (the fence or
  prose around the view, aliases in `ALIASES`, certain fixes, unknown props, open tags) and
  reports each as a `repaired` diagnostic (`docs/spec/catalog-fixes.md#repairs`).
- Writability: briefs and collected answers in `qa/writability`, scored by
  `views_catalog::score` (`Brief`, `Score`, `Summary`, `PASS_RATE`) and tabled per catalog
  version by `cargo xtask writability`. A component without a brief fails the tests unless it
  is listed in `qa/writability/uncovered.txt`; a new component ships with a brief that passes.

- `ui` takes the library at `f086d9a`, and Views patches in the library's copy of the framework
  from the same commit, so right-to-left paragraphs wrap in reading order. A patch does not
  carry over to an app: each app adds the same `[patch.crates-io]` stanza itself, or the path
  form when it builds the library from its own checkout (`docs/integration.md`). Without it the
  app still builds, with right-to-left paragraphs wrapped in drawn order.
- The catalog's conversation tier (`docs/spec/catalog-tiers.md`): `StepTrail`,
  `RecommendationCard` and `ResultCarousel` for views written in a conversation, drawn with the
  library's extra components (`ui::extra`). No tier admits a gate. New: `Tier`, `Host::tier`,
  `FixtureHost::in_tier`, `admits`, `added`, `GATES`, `is_gate`, `check_in`, `validate_in`,
  `validate_complete_in`, `validate_artifact_in`, `authoring_guide_in`, `tier_guide`, and the
  codes `gate-component`, `outside-tier` and `view-action`.
- View actions: `actions` on `<View>`, `view_actions` and `ViewAction`; `ConversationHost`,
  `Conversation` and `SentAction` in `views-artifacts` forward a declared action from a press of
  the reader. `Request::act` and `Act` carry the reader's act. `ViewTools` checks views in the
  conversation tier (`with_tier` for another).
- `ui` takes the library at `831eac8` and `isonomic-ui-extra` from the same commit; an app that
  patches the library to its own checkout patches `isonomic-ui-extra` too.

- `ui` names the component library by its new address,
  `https://github.com/isonomic-org/isonomic-ui-kit` (the crate is still `isonomic-ui`), at
  `ef4cf32`. An app that patches the library to its own checkout patches the new address; if
  any of its crates still names the former address, it patches that one too, with the same
  path (`docs/integration.md`).

## 1.0.0 (2026-12-13)

The first stable release. From here the crates follow semantic versioning (README,
"Stability"): a new variant, field, prop, component or diagnostic is a minor change, and the
host API of 1.0.0-rc.6 is kept as it is and added to. A host on 1.0.0-rc.6 changes nothing
but the tag it pins. Since 1.0.0-rc.6, shared state is pushed to viewers: a store tells its
viewers of each change, so a pane redraws when another viewer writes, with no polling, and
`SyncedStore` keeps copies of shared state in different processes in step through the host,
with stated rules for writes that cross. `TextField` also takes `type="url"` and `type="tel"`, and the new crate `views-artifacts`
holds the view tools a model calls, `view_create` and `view_update`.

### Added

- `SharedStore::subscribe` and `unsubscribe` (defaults that do nothing, so existing stores
  compile unchanged), `Change`, `Listener` and `ListenerId`: a store tells its viewers of each
  change, and `ViewPane` redraws on it without polling. `MemoryStore` tells its listeners.
  `Runtime::watch_shared` and `unwatch_shared`.
- `SyncedStore`, `Write`, `WriteKind`, `Stamp` and `MAX_CLOCK`: a copy of `shared` kept in step with
  copies in other processes through the host, with conflict rules for writes that cross
  (`docs/spec/runtime-shared.md`).
- `views-artifacts`, a new headless crate: the `view_create` and `view_update` tools a model
  calls (`ViewTools`, with closed and bounded input schemas from `ViewTools::specs`), the
  contract's result object (`ToolResult`), and the versioned store behind them
  (`ArtifactStore`, with `MemoryStore` in memory). A conversation holds at most 16 views and 50
  versions of each by default (`Caps`).
- `TextField type="url"` and `type="tel"`: a web address and a phone number field, which tell
  the platform's autofill and assistive technology what they hold.

### Changed

- README, "Stability": a component's accepted children, props and prop values may widen in a
  minor release, never narrow.

### Fixed

- A request the host answers `Reply::Later` while `MAX_WAITING` others are waiting, which fails
  at once, is now told to the host through `Host::cancel(ticket)`, as a cancelled or timed-out
  request is, so the host no longer keeps a ticket nothing will settle.

## 1.0.0-rc.6 and earlier

The section for 1.0.0-rc.6 is in [docs/changelog-1.0.0-rc.6.md](docs/changelog-1.0.0-rc.6.md);
the one for 1.0.0-rc.5 is in [docs/changelog-1.0.0-rc.5.md](docs/changelog-1.0.0-rc.5.md);
those for 1.0.0-rc.4 and 1.0.0-rc.3 are in
[docs/changelog-1.0.0-rc.4.md](docs/changelog-1.0.0-rc.4.md); those for 1.0.0-rc.2,
1.0.0-rc.1 and the work before them are in
[docs/changelog-1.0.0-rc.2.md](docs/changelog-1.0.0-rc.2.md).
