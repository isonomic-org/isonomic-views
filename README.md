# isonomic-views

Isonomic Views: a Rust engine that renders a small declarative document into native Isonomic UI
components, live, while the document is still being written. It is how artifacts work in
Isonomic Chat.

```xml
<View version="0.1" shared={{ seats: 25, price: 49 }}>
  <Col class="gap-3 p-4">
    <Heading>Seat cost calculator</Heading>
    <Slider bind={shared.seats} min={1} max={500} />
    <NumberInput bind={shared.price} prefix="$" />
    <Stat label="Annual cost" value={currency(shared.seats * shared.price * 12)} />
  </Col>
</View>
```

- Features: [FEATURES.md](FEATURES.md). Spec: [docs/spec.md](docs/spec.md).
- Building, testing and sending a change: [CONTRIBUTING.md](CONTRIBUTING.md).
- Chat runtime contract: [docs/artifact-contract.md](docs/artifact-contract.md).
- Producing views from a model (tools, prompt, streamed calls): [docs/producing-views.md](docs/producing-views.md).
- Embedding a view in an app: [docs/integration.md](docs/integration.md); a working app is
  [examples/host-demo](examples/host-demo). Changes: [CHANGELOG.md](CHANGELOG.md).

## Stability

From 1.0 the crates follow semantic versioning, all at one version. The crates are not
published to a registry: an app takes them from git at a release tag, and the versioning
applies to those tags. The public API is that of `views-gpui` (the crate an app embeds), the
headless crates `views-expr`, `views-markup`, `views-ir`, `views-runtime`,
`views-catalog` and `views-artifacts`, and `ui`. `ui` re-exports the component library at the commit in `UI_REF`,
so that library's own API follows its own releases.

- Public enums that may grow (diagnostics and severities, effects, events, patches, values,
  errors, replies, prop types) are `#[non_exhaustive]`: a `match` outside the crate needs a
  `_` arm, and a new variant is a minor change.
- Structs an app builds (`Limits`, `Time`, `Edit`, `Diagnostic`, `FixtureHost`, …) are
  `#[non_exhaustive]` too and are made with a constructor or `Default` and `with_*` setters
  (`Limits::default().with_max_nodes(500)`), never a struct literal; structs an app only reads
  are `#[non_exhaustive]` as well. A new field, prop, component or diagnostic code is a
  minor change. A component's accepted children, props and prop values may widen in a minor
  release, never narrow.
- Not covered: items marked `#[doc(hidden)]` (hooks for tests and the screenshot tool), the
  `views_gpui::fixtures` module, and the `test-support` and `headless` features.
- The minimum Rust version is the toolchain the project is built and tested with, pinned in
  `rust-toolchain.toml` and set as every crate's `rust-version` (1.98 now). It may rise in a
  minor release.

## Commands

Cargo takes Isonomic UI from git at the commit in `UI_REF`. `cargo xtask scratch-host`, which
checks how an app patches the library to its own copy, also needs it checked out next to this
repository (CI does the same). Both repositories are public, so HTTPS needs no credentials:

```sh
git clone https://github.com/isonomic-org/isonomic-ui-kit.git ../isonomic-ui
git -C ../isonomic-ui checkout "$(cat UI_REF)"
```

```sh
cargo test                       # headless crates (default members)
cargo test --workspace           # everything, including the renderer (needs a GPU or Mesa)
cargo run -p views-playground    # the live editor
cargo run -p views-host-demo     # an app that embeds a view
cargo xtask screenshots          # render the corpus offscreen, light and dark
cargo xtask report               # parse / evaluate / build timings
cargo xtask guide                # regenerate the authoring guide, JSON Schema and icon list
cargo xtask guide --check        # fail if docs/generated.sha256 is stale
cargo xtask deps                 # dependency allow-list and layers of the headless crates, then tidy
cargo xtask tidy                 # no keys, account numbers, storage addresses or home paths
```

On Linux the renderer needs Vulkan; Mesa's software driver (`mesa-vulkan-drivers`) is enough
for offscreen screenshots.

## Licence

Copyright 2026 Anud Inc. Isonomic Views is free software, licensed under the GNU General
Public License, version 3 or (at your option) any later version (`GPL-3.0-or-later`).
See [LICENSE](LICENSE).
