# Isonomic Views: specification

Isonomic Views renders a small declarative document into native Isonomic UI components, live,
while the document is still being written. It is the engine behind artifacts in Isonomic Chat,
and later live blocks in documents, dashboards over tables and third-party apps. It is a
general engine, not a chat feature.

A view does the job of an HTML block with no browser: no DOM, no CSS cascade, no JavaScript.
It paints while it streams, binds to live data, keeps state (including state shared between
viewers), has no ambient authority, and looks native in light and dark because it can only use
design tokens.

Area specs:

| Area | File | Crate |
| --- | --- | --- |
| Formula language | [spec/expressions.md](spec/expressions.md), [spec/locale.md](spec/locale.md) | views-expr |
| Markup and the streaming parser | [spec/markup.md](spec/markup.md), [spec/mixed-output.md](spec/mixed-output.md) | views-markup |
| Node map, IDs, patches, limits | [spec/ir.md](spec/ir.md) | views-ir |
| State, bindings, actions, host | [spec/runtime.md](spec/runtime.md), [spec/runtime-time.md](spec/runtime-time.md), [spec/runtime-requests.md](spec/runtime-requests.md), [spec/runtime-shared.md](spec/runtime-shared.md), [spec/runtime-steps.md](spec/runtime-steps.md) | views-runtime |
| Pointer and keyboard events | [spec/runtime-events.md](spec/runtime-events.md) | views-runtime |
| Forms | [spec/runtime-forms.md](spec/runtime-forms.md) | views-runtime |
| Catalog, schema, guide, validator | [spec/catalog.md](spec/catalog.md), [spec/catalog-tiers.md](spec/catalog-tiers.md), [spec/catalog-panes.md](spec/catalog-panes.md), [spec/catalog-validator.md](spec/catalog-validator.md), [spec/catalog-generated.md](spec/catalog-generated.md), [spec/catalog-tokens.md](spec/catalog-tokens.md) | views-catalog, views-artifacts |
| Renderer and playground | [spec/renderer.md](spec/renderer.md), [spec/renderer-limits.md](spec/renderer-limits.md), [spec/renderer-fields.md](spec/renderer-fields.md), [spec/renderer-layout.md](spec/renderer-layout.md), [spec/renderer-feedback.md](spec/renderer-feedback.md), [spec/renderer-overlays.md](spec/renderer-overlays.md), [spec/renderer-host.md](spec/renderer-host.md), [spec/renderer-tables.md](spec/renderer-tables.md), [spec/renderer-data-views.md](spec/renderer-data-views.md), [spec/renderer-navigation.md](spec/renderer-navigation.md), [spec/renderer-charts.md](spec/renderer-charts.md), [spec/renderer-drawing.md](spec/renderer-drawing.md), [spec/renderer-math.md](spec/renderer-math.md), [spec/renderer-selection.md](spec/renderer-selection.md), [spec/renderer-text.md](spec/renderer-text.md), [spec/renderer-names.md](spec/renderer-names.md), [spec/renderer-tools.md](spec/renderer-tools.md), [spec/renderer-presentation.md](spec/renderer-presentation.md) | views-gpui, views-playground |
| Create and update operations | [artifact-contract.md](artifact-contract.md), [producing-views.md](producing-views.md) | (contract for the chat runtime) |

What the engine does today: [FEATURES.md](../FEATURES.md). What changed in each release:
[CHANGELOG.md](../CHANGELOG.md).

## Crates

```
views-expr        formula language. Depends on no other crate here.
views-markup      streaming, never-failing parser.
views-ir          node map, stable IDs, patches, diffing, serialization, limits.
views-runtime     state scopes, reactive cache, bindings, actions, the Host trait.
views-catalog     registry, prop schemas, JSON Schema, authoring guide, validator.
views-artifacts   the view tools a model calls (view_create, view_update) and their store.
ui                the single re-export of the component library.
views-gpui        renderer: keyed reconciler from the node map to components.
views-playground  source on the left, live render on the right, diagnostics, replay.
views-host-demo   (examples/) an app that embeds a view; see docs/integration.md.
xtask             screenshots, report, guide generation, dependency allow-list.
```

The first six crates do not depend on the UI framework and build and test anywhere. They
contain no network, file or process access; CI checks their dependency closure against an
allow-list (`cargo xtask deps`). They stand in layers, `views-expr` < `views-markup` <
`views-ir` < `views-runtime` < `views-catalog`: each depends (normal, build or dev) only on the
workspace crates before it, so `views-expr` depends on none, and the same task fails otherwise.
`cargo xtask tidy` (also run by `deps`) reads every text file, the branch name and the pull
request's title and text for a private key, an access key or token, a twelve-digit account
number, a storage address or a path into a home folder; a finding names the place and the rule,
never the matched text.

Only `ui` names the component library. It re-exports Isonomic UI (`isonomic-ui`) from git at the
commit in `UI_REF`; an app may patch that git source to its own checkout. Moving `UI_REF` is a
deliberate change made together with the rev in `crates/ui/Cargo.toml` and `Cargo.lock` (`cargo
xtask deps` checks the two pins agree). Inside the renderer, only `views-gpui/src/style.rs`
reads the library's theme or names its icons; every other file draws with `style::Tokens`.
`cargo xtask deps` reads every source file under `crates/views-gpui/src` (tests are exempt)
and fails on one other than `style.rs` that names a theme, token or icon type, reads an app
global, draws an icon by its path or includes code from elsewhere, and on a `pub use` or
`pub type` in `style.rs` that hands one of these on under another name.
It also fails when a package other than `ui` names the library or the framework: an identifier
that is such a crate path in a `.rs` file (comments and strings aside), or a dependency on one
in a `Cargo.toml`. The names are read from the dependencies of `crates/ui/Cargo.toml` and,
in `Cargo.lock`, the packages those depend on directly.

## Decisions

1. **Source is markup a model already writes well.** Tags are components, attributes are props,
   `class` takes a defined subset of utility classes, `{...}` holds expressions.
2. **The parser never fails.** Every prefix of every document yields a usable tree. Errors are
   diagnostics with positions.
3. **The internal form is a flat node map keyed by stable ID.** IDs do not change as text
   arrives or when an unrelated part of the source is edited. Changes are patches.
4. **Two ways to write: create (stream) and update (find/replace edit).** See the contract.
5. **State in three scopes**: `local` (per viewer, not saved), `shared` (saved, identical for
   everyone, behind a storage trait), `data` (read from the host). A fourth, `request`, is
   read-only and tells whether a request to the host is pending or failed.
6. **Expressions are pure and total**, with a step limit and a reactive dependency graph.
7. **Actions are declarative.** Host actions go through the host trait, which denies by default.
8. **A versioned catalog** generates a JSON Schema and an authoring guide; the validator emits
   machine-readable diagnostics.
9. **Tokens only.** Arbitrary colors and sizes are rejected.
10. **Hard limits** on nodes, depth, text, list length, expression steps and render time.
