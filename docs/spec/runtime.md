# State, bindings, actions and the host (views-runtime)

## Scopes

| Scope | Who sees it | Saved | Written by |
| --- | --- | --- | --- |
| `local` | one viewer | no | actions, binds |
| `shared` | every viewer, identically | yes, through `SharedStore` | actions, binds |
| `data` | every viewer | no (host-owned) | read-only |

Starting values come from `<View local={{...}} shared={{...}}>`. When the document changes,
new fields are added and existing values are kept. `SharedStore` has an in-memory
implementation (`MemoryStore`); a collaborative store implements the same trait later. Every
viewer holds the same store; `Runtime::sync` picks up other viewers' changes by version.

`data.<name>` is requested from the host once per name; a denied request yields null and a
`host-denied` diagnostic.

## Reactive cache

Each evaluated binding is cached per (node, prop, instance) with the state paths it read.
A write to a path invalidates only entries whose paths overlap it (one is a prefix of the
other). Inside `For`, the item variable maps to its stored path (`shared.items.3`) when the
list is a stored list, so `bind={item.done}` writes to the right place and dependencies are
precise. `Runtime::evals` counts cache misses; a test asserts that moving a slider re-evaluates
exactly the one binding that reads it.

## Text and runs

`Runtime::runs(node, frame)` gives a node's content as styled runs: its text and
`{expression}` children and those of the inline tags inside it (`INLINE_TAGS`: Strong, Em,
Underline, Strike, Mono, Link), up to 16 levels deep. A run carries its text and a `RunStyle`
(five flags and the innermost `Link` node). Neighbouring runs never share a style, a
whitespace-only gap between two children is one space, the whole is trimmed, and its length is
bounded by the text limit. `Runtime::text` is the runs joined.

## Actions

`set(path, value)`, `toggle(path)`, `append(path, item)`, `remove(path, index | x => cond)`,
`reset(path?)`, `query(name, args?, into)`, `call(name, args?, into?)`, `open(target)`.
Several actions are separated by `;`. `event` holds the new value in `onChange`.
Paths must name `local.*` or `shared.*` state (or a loop item standing for one).

## The host

`trait Host { data, query, call, open, image, slot }`. Every method denies by default; `DenyAll`
is the default host. Views have no network, files, data or images of their own. `FixtureHost`
is an in-memory host for tests, screenshots and the playground.

## Images

`Runtime::image(node, prop, frame)` evaluates the asset name and asks `Host::image` for its
bytes, once per name; the answer is kept until `forget_images`. A denial or failure is a
`host-denied` diagnostic on the node. A name that is a location (`is_location`: a URL, a data
URL, a path) is `url-not-allowed` and never reaches the host. Bytes over `MAX_IMAGE_BYTES`
(8 MB) are refused. `FixtureHost::with_image` grants an image in tests.

## Slots

`<Slot name="...">` is a place whose content the host draws, for things the engine cannot
render (an editor's rich text with its own undo and sync). `Runtime::slot(node, frame)` asks
`Host::slot(name)`; a denial (the default) is a `host-denied` diagnostic. A grant returns a
`SlotRequest { node, inst, name }`. The node ID and loop instance are stable while the view
streams and when unrelated source is edited, so the host can key its own state on them.
