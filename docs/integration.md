# Embedding a view in an app

This guide is for an app that shows Isonomic Views: a chat that renders artifacts, a document
with live blocks, a dashboard. It covers the whole surface an app needs. Everything named here
is exported from `views-gpui`, so the app depends on that crate (and `ui`, which it already
uses for its own UI) and nothing else.

A runnable app that does all of this is in [`examples/host-demo`](../examples/host-demo):
`cargo run -p views-host-demo` opens it, and its smoke test (`tests/smoke.rs`) drives it
headless in CI.

## 0. Get a release

Use the same git revision for every Views crate. The example below is for the upcoming
1.2.0 release. Until the tag exists, replace both `tag` entries with `rev` entries naming the
same tested commit. The existing `v1.1.0` tag points to `c4d99b7` and declares version 1.0.0.
Use the git revision in the lockfile to identify that release.

```toml
[dependencies]
views-gpui = { git = "https://github.com/isonomic-org/isonomic-views", tag = "v1.2.0" }
ui = { git = "https://github.com/isonomic-org/isonomic-views", tag = "v1.2.0" }
```

`ui` takes the component library from git at the commit in `UI_REF`, at the library's address
`https://github.com/isonomic-org/isonomic-ui-kit` (the crate is still named `isonomic-ui`). An
app that builds the library from its own checkout points that git source at it once, in its
workspace manifest, so one copy is linked (two copies do not resolve); the same stanza serves
every crate that takes the library from that source. `ui` also takes the library's extra
components (`isonomic-ui-extra`, re-exported as `ui::extra`), so the stanza names both:

```toml
[patch."https://github.com/isonomic-org/isonomic-ui-kit"]
isonomic-ui = { path = "../isonomic-ui/crates/ui" }
isonomic-ui-extra = { path = "../isonomic-ui/crates/extra" }
```

The library's former address, `https://github.com/isonomic-org/isonomic-ui`, redirects to the
new one, but to cargo each address is a source of its own. An app in which any crate still
names the former address patches that source too, with the same path, so both resolve to the
one checkout:

```toml
[patch."https://github.com/isonomic-org/isonomic-ui"]
isonomic-ui = { path = "../isonomic-ui/crates/ui" }
isonomic-ui-extra = { path = "../isonomic-ui/crates/extra" }
```

The library also carries its own copy of the framework: its macros find the library's crate
by name, and it wraps right-to-left paragraphs (Hebrew, Arabic) in reading order. Cargo reads a
patch only in the app's own workspace manifest, so Views' patch does not reach the app: every
app patches the copy in itself, once, at the commit in `UI_REF`, and never names it outside
`[patch]`. Without it the app still builds, but right-to-left paragraphs longer than one row
wrap in drawn order.

```toml
[patch.crates-io]
gpui-pre-macros = { git = "https://github.com/isonomic-org/isonomic-ui-kit", rev = "f086d9a4e549935f85af8c29bd0048d379f34638" }
gpui-pre = { git = "https://github.com/isonomic-org/isonomic-ui-kit", rev = "f086d9a4e549935f85af8c29bd0048d379f34638" }
```

An app that builds the library from its own checkout takes the copy from there instead:

```toml
[patch.crates-io]
gpui-pre-macros = { path = "../isonomic-ui/vendor/gpui-pre-macros" }
gpui-pre = { path = "../isonomic-ui/vendor/gpui-pre" }
```

The checkout must be at the commit in `UI_REF` or a later one that keeps what Views uses.
`cargo xtask scratch-host` resolves a separate app against the current Views commit. It
checks that `isonomic-ui` and `isonomic-ui-extra` each resolve once from that checkout.
Add `--build` to compile the app. See [the changelog](../CHANGELOG.md) for release notes.

## 1. Set up

The app initialises the component library once and registers its asset source, which holds
the icons views use:

```rust
ui::application().with_assets(ui::assets::AllAssets).run(|cx| {
    ui::init(cx);
    // open windows …
});
```

## 2. Make a view

```rust
use std::rc::Rc;
use views_gpui::{Limits, MemoryStore, ViewPane};

let pane = cx.new(|_| ViewPane::with_host(source, host.clone(), MemoryStore::handle(), Limits::default()));
```

- `source` is the view's markup. It may be empty or a prefix: a view being written starts
  from `""` and is streamed into.
- `host` is the app's `Rc<dyn Host>` (section 4). `ViewPane::new(source)` uses `DenyAll`,
  which grants nothing.
- The store holds the `shared` scope. Give every viewer of the same view the same store, and
  implement `SharedStore` to save it (section 5).
- `Limits::default()` caps nodes, depth, text, list length, expression steps, and the
  elements and time of one frame. The element count makes a cut the same on every machine.
  Change a cap with its setter: `Limits::default().with_max_nodes(500)`.

A `ViewPane` is an entity; put it in the app's element tree like any other
(`.child(pane.clone())`). It fills the width and height it is given, lays out responsively,
and scrolls vertically when the view is taller.

Tab and Shift-Tab move the focus through the window's controls only from somewhere inside the
window: the binding belongs to the window's root, and with nothing focused no key reaches it.
Keep a focus handle on the app's own root element (`.track_focus(&handle)`) and focus it
while nothing else has the focus, at the start and after the focused control went away:

```rust
if window.focused(cx).is_none() {
    self.focus.focus(window, cx);
}
```

`examples/host-demo` does this at the top of its `render`.

## 3. Feed it markup

| Call | When |
| --- | --- |
| `append(chunk, cx)` | the source arrives in pieces (streaming). Every prefix renders. |
| `set_source(source, cx)` | the whole source is replaced. |
| `apply_edits(&[Edit::new(find, replace)], cx)` | an update as find/replace edits; all or nothing. |

Each returns the `Patch`es it caused (`apply_edits` returns `Result<Vec<Patch>, EditError>`;
an error changes nothing and its `Display` says which edit failed). Node IDs are stable: a
node that is still there keeps its ID, and therefore its component state (typed text, open
sections, sort order), across streaming, edits and whole replacement. The wire format for
create and update is in [artifact-contract.md](artifact-contract.md).

## 4. The host: data, actions and requests

A view has no network, files or data of its own. Everything it needs from outside goes through
the app's `Host`, and every method denies unless the app overrides it:

```rust
use views_gpui::{Host, HostError, Value};

struct AppHost { /* the app's state, in RefCells */ }

impl Host for AppHost {
    fn data(&self, name: &str) -> Result<Value, HostError> { /* data.<name> */ }
    fn call(&self, name: &str, args: &Value) -> Result<Value, HostError> { /* call(name, args) */ }
    fn notify(&self, _text: &str) -> Result<(), HostError> { Ok(()) }
}
```

| Method | The view's side |
| --- | --- |
| `data(name)` | reads `data.<name>`; asked once per name |
| `query(name, args)`, `call(name, args)` | the `query` and `call` actions |
| `query_begin`, `call_begin` | the same, for an answer that comes later (below) |
| `open(target)` | the `open` action, a `Link to` and a link in `Markdown`; nothing else opens a link |
| `image(asset)` | `Image asset`, `Avatar asset` and a picture in `Markdown`; views cannot name URLs |
| `slot(name)` | `<Slot>`: content the app draws (`ViewPane::set_slot_content`) |
| `notify(text)`, `confirm(text)`, `dialog(title)` | overlays outside the view's box |
| `time()` | `today()`, `now()` and `Timer`: `Some(Time::new(seconds, offset_minutes))`; none means they stay null and still |
| `context()` | a `HostContext`: the reader's locale and zone name, the look, text scale and reduced motion, and the engine's words translated (`with_word`); read every frame, English and the app's own presentation by default ([spec/locale.md](spec/locale.md)) |
| `contain_overlays()` | `false` lets the view's popups reach over the window; `true`, the default, keeps them in the pane (below) |

Return `HostError::Denied` for what the app does not grant and `HostError::Failed` for what
went wrong; the view reads the message as `request.<name>.error`, and the pane lists it in
its diagnostics.

**Data that changes.** The pane caches each `data.<name>` answer. When the app's data changes,
it says so and the pane asks again; state and component state are kept:

```rust
pane.update(cx, |p, cx| p.reload_data(Some("orders"), cx)); // or None for every source
```

**Answers that come later.** A host that fetches returns `Ok(Reply::Later)` from
`query_begin` or `call_begin` and keeps the request's `ticket`. While it waits,
`request.<name>.pending` is true and the actions after the request wait too. When the answer
arrives:

```rust
pane.update(cx, |p, cx| p.settle(ticket, Ok(value), cx)); // or Err(HostError::Failed(..))
```

`pane.read(cx).waiting()` lists the requests not settled yet. Settle after returning from
`*_begin`, never from inside it.

A request stops waiting without its answer when the view runs `cancel("orders")`, when the
node that started it leaves the view, or when it has waited longer than
`pane.update(cx, |p, _| p.set_request_timeout(Some(30.0)))` allows (host time, checked each
frame; it then fails with "timed out"). The host hears each ticket through `Host::cancel`, and
a late `settle` for one does nothing. A cancel or a timeout also gives the effect
`Effect::Cancelled`, which names them; a request whose node left gives no effect.

**Popups inside the pane.** Everything a view opens over other content stays inside the
pane's own bounds by default: the pane draws it in a layer over its content, places it beside
what opened it and clips it to its box. That covers a `Popover`, a `Menu`, a `Tooltip`, the
lists of `Select`, `Combobox` and a multiple `Select` (the last two under a search field; a single choice
that is not `required` has a "No choice" row), the calendar of a `DatePicker` (with a typed
time field under it for `time`), the grid of a `MonthPicker`, a `Dialog`, the question of
`confirm` and notifications (in the pane's top corner, three at most, each going by itself
after five seconds like the window's own; the demo app's notifications now show there). A
`TimePicker` is a typed field with no list, a text field has no right-click menu (its keys
still cut, copy and paste), a finger's long press or double tap selects no text (the touch
handles and edit menu would be placed by the window; taps, quick taps on buttons, slow taps and
scrolling still work), a chart shows no hover box (the wheel still scrolls over it) and a tag's
remove button no tooltip. Popups take the keys: Up, Down, Home and End move along
a list, Enter or Space chooses, Escape closes the innermost popup and gives the focus back to
the popup or dialog it was opened from; a dialog or a question takes the focus and keeps it,
scrolls when it is taller than the pane, and the view's `onKey` waits while one is open.

A host whose view may reach over the whole window, as the app's own popups do, returns
`false` from `Host::contain_overlays`. The pane asks once, when it is made, and the view has no
say. An app can still contain such a pane with
`pane.update(cx, |p, cx| p.set_contained(true, cx))`; `set_contained(false)` takes back only
the app's own `true`, never the host's requirement, and `p.contained()` says which applies.
`FixtureHost` lets popups reach over the window unless it is made with `.contained()`.

Only one thing cannot be kept inside the pane: the system's input method window (the
candidate list of an input method while composing text) belongs to the system and is placed by
it.

## 5. State

A view has three scopes it reads (`local`, per viewer; `shared`, saved and the same for every
viewer; `data`, from the host) and a read-only fourth, `request`. From outside:

```rust
let seats = pane.read(cx).state("shared.seats");
pane.update(cx, |p, cx| p.set_state("local.filter", Value::str("open"), cx))?;
```

`set_state` writes `local.*` and `shared.*` only. To save `shared`, implement `SharedStore`
(`get`, `set`, `init`, `version`) over the app's storage and pass it as the store. A store that
also implements `subscribe` and `unsubscribe` tells the pane of every change, made by another
viewer or arriving from elsewhere, and the pane draws the new values at once; `MemoryStore`
and `SyncedStore` do. With a store that does not, call `pane.shared_changed(cx)` after a
change from elsewhere.

To keep `shared` in step across processes, give each copy a `SyncedStore` with its own replica
number. Send what `take_outgoing()` returns to the other copies over the app's own channel and
hand what arrives to `receive(writes)`; a copy that joins late takes `writes()` from any other.
Writes that cross are settled the same way on every copy (`docs/spec/runtime-shared.md`).

## 6. Hearing what the view did

Every list of actions the pane runs is emitted as a `ViewEvent`:

```rust
cx.subscribe(&pane, |app, pane, event, cx| {
    let ViewEvent::Acted(effects) = event else { return };
    for effect in effects {
        match effect {
            // A request that failed, refused by the host or with an answer that could not
            // be stored, at once or later: ok false and the message.
            Effect::Host { request, ok, message } => { /* "call approve", true, None */ }
            Effect::Set { path, value } => { /* "shared.approved", … */ }
            // An action that could not run, such as a malformed one or a refused write.
            Effect::Error(why) => { /* "set: …" */ }
            _ => {}
        }
    }
})
.detach();
```

The usual loop: the view's `call("approve", …)` reaches `Host::call`, which changes the app's
data; the app hears `Effect::Host { request: "call approve", ok: true, .. }` and calls
`reload_data`. `ViewEvent`, `Effect` and the other enums a host matches (`Value`, `Severity`,
`Patch`, `HostError`, `EditError`, `Tone`, …) are `#[non_exhaustive]`, so match with a `_`
arm.

## 7. Theme

Views draw only with the theme's tokens, so they follow the app's light or dark mode:

```rust
use views_gpui::{Appearance, appearance, set_appearance};

set_appearance(Appearance::Dark, cx); // every window draws again
assert_eq!(appearance(cx), Appearance::Dark);
```

The reading direction, the text scale and reduced motion are app settings too
(`docs/spec/renderer-presentation.md`):

```rust
use views_gpui::{Direction, set_direction, set_reduce_motion, set_text_scale};

set_direction(Direction::of_locale("ar-EG"), cx); // right to left
set_text_scale(1.5, cx); // 150 percent, held to 50 to 300
set_reduce_motion(true, cx); // or follow_system_motion(cx)
```

## 8. Errors

Nothing panics on a bad source: the parser never fails, and every prefix of every document
renders. Problems are reported, not thrown:

- `pane.read(cx).diagnostics()` lists everything wrong with the view (parse errors, limits,
  catalog checks, runtime errors and denied host requests) as `Diagnostic { code, severity,
  message, span, node, hint }`. `span` is a byte range in the source.
- `apply_edits` returns an `EditError`; `HostError` and `EditError` implement
  `std::error::Error`.
- A failed request is `request.<name>.error` inside the view and `Effect::Host { ok: false }`
  outside it.

## 9. Testing an app's integration

Tests run headless with the `ui` crate's `test-support` feature and a software Vulkan driver
on Linux. The UI platform must be created on the main thread, so such a test file sets
`harness = false` in `Cargo.toml` and has its own `main`; see `examples/host-demo/tests/smoke.rs`.
`FixtureHost` is a ready-made host with fixed data and results, requests answered later
(`with_later`) and a clock that only moves when told (`with_time`, `advance`). Make it with
`FixtureHost::default()` and its `with_*` setters (`with_data`, `with_result`, `with_slot`,
`with_image`, `contained`); a host's own tests can build a `Request` with `Request::new` and a
`SlotRequest` with `SlotRequest::new`.

## 10. A view as a block in another app

An app that holds views as blocks of its own, such as a grid block or an editor block, uses
the same pane with four more pieces. Nothing here needs a new host: the block's app is the
host, as in section 4.

- **Content in and out.** The block stores the view's markup: `pane.read(cx).source()` gives
  it, `ViewPane::new(&saved)` or `set_source(&saved, cx)` brings it back, and `apply_edits`
  takes changes while the block is edited. Node IDs stay stable across these, so state and
  focus survive an edit.
- **App content inside the view.** A `<Slot name="…">` is drawn by the app
  (`ViewPane::set_slot_content`), for content of the block's own engine inside the view.
- **Theme.** `set_appearance` (section 7) switches every view at once; a block never passes
  colors of its own.
- **Focus.** When Tab reaches the block, call `focus_into(false, window, cx)` (or
  `focus_into(true, …)` for Shift-Tab). Tab then moves through the view's controls and on to
  the app's in one order. When it returns false the view has nothing to focus and the block
  keeps the focus. When the reader presses Escape and nothing in the view takes it, the pane
  emits `ViewEvent::Escaped`; the block takes the focus back:

```rust
cx.subscribe_in(&pane, window, |block, _pane, event, window, cx| {
    if let ViewEvent::Escaped = event {
        window.focus(&block.focus, cx);
    }
})
.detach();
```

## 11. Producing views from a model

The app draws views; the code that runs the model writes them. That side uses the headless
`views_artifacts::ViewProducer` and needs nothing from this crate: it registers
`tool_definitions()`, adds `system_prompt(guide)` to the system prompt, runs each finished
call with `handle(store, name, input_json)`, and for a live preview feeds a streamed call's
argument fragments to `begin(name)`, `push(delta)`, then `finish` or `cancel`. The steps and
the messages it sends here are in [producing-views.md](producing-views.md).

The app's part, per tool call:

- **Preview opened**: for a new view, make a `ViewPane` from `""` (section 2). For an update,
  preview on the view's existing pane once its id is known, so the person's local and shared
  values stay.
- **Preview changed**: `append(appended, cx)` for a new view; `set_source(source, cx)` on the
  view's pane for an update (section 3). Every prefix draws and node ids stay stable. An
  update's preview can add new state fields to the live pane (artifact-contract.md,
  `view_update`); a cancel or refusal does not take them away.
- **Stored**: read the version from the store, `set_source` it and `show` it on the
  `ConversationHost`; the view now answers presses.
- **Cancelled** or **Refused** (finished, stored nothing): remove a new view's pane; set an
  updated view back to its stored version.
