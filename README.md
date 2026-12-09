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

- Spec: [docs/spec.md](docs/spec.md). Status: [docs/status.md](docs/status.md).
  Resume point: [docs/PROGRESS.md](docs/PROGRESS.md).
- Chat runtime contract: [docs/artifact-contract.md](docs/artifact-contract.md).
- Embedding a view in an app: [docs/integration.md](docs/integration.md); a working app is
  [examples/host-demo](examples/host-demo). Changes: [CHANGELOG.md](CHANGELOG.md).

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
cargo xtask deps                 # dependency allow-list for the headless crates
```

On Linux the renderer needs Vulkan; Mesa's software driver (`mesa-vulkan-drivers`) is enough
for offscreen screenshots.

## Licence

Copyright 2026 Anud Inc. Isonomic Views is free software, licensed under the GNU General
Public License, version 3 or (at your option) any later version (`GPL-3.0-or-later`).
See [LICENSE](LICENSE).
