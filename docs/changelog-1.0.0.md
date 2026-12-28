# Changelog: 1.0.0

The section of [CHANGELOG.md](../CHANGELOG.md) for 1.0.0, moved here to keep that file
under the size limit.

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
