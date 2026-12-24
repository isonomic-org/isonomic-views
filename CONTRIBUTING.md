# Contributing

Report a bug or suggest a change in an issue; report a security problem as
[SECURITY.md](SECURITY.md) says. The spec is [docs/spec.md](docs/spec.md) and the pages it
links to.

## Build and test

[README.md](README.md) lists every command and what to check out. Before you open a pull
request, run what CI runs:

```sh
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test --workspace
cargo xtask deps
cargo xtask guide --check
```

On Linux the renderer and its tests need these packages:

```sh
sudo apt-get install mesa-vulkan-drivers libvulkan-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libwayland-dev libxcb1-dev libx11-xcb-dev libasound2-dev libfontconfig-dev libfreetype-dev \
  libssl-dev
```

When a change alters what a view looks like, run `cargo xtask screenshots` and look at the
result in light and dark. When it alters behaviour, update the spec page that describes it,
and `CHANGELOG.md` when an app or a view would notice.

## How the code is kept

- The parser never fails: every prefix of every document gives a tree, and no input panics.
- Node IDs are stable: a node keeps its ID while text streams in and when an unrelated part
  of the source is edited, because component state hangs off it.
- `views-expr`, `views-markup`, `views-ir`, `views-runtime`, `views-catalog` and
  `views-artifacts` do not depend on the UI framework and have no network, file or process
  access. Each depends only on the crates before it, so `views-expr` depends on none.
- Only the `ui` crate names the component library, and inside `views-gpui` only `style.rs`
  reads the theme or names icons.
- Views and the renderer use design tokens, never raw colors, sizes or durations.
- Everything a view needs from outside goes through `Host`, which denies by default.
- Tests use no network and no real timers; the fixture host's clock moves time.
- Files stay under 20 KB, `Cargo.lock` aside.
- New public types follow "Stability" in [README.md](README.md).
