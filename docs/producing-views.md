# Producing views from a model

For the code that runs the model: the agent engine, the harness that streams a provider's
reply and runs its tool calls. It turns view tool calls into stored views and keeps the chat
app's live preview in step. Everything here is in the headless crate `views-artifacts`; it
knows no provider's wire format and takes and gives plain JSON. The tools' contract is
[artifact-contract.md](artifact-contract.md); the app's side is [integration.md](integration.md).

## Once, when a conversation starts

```rust
use views_artifacts::{Guide, MemoryStore, ViewProducer};

let views = ViewProducer::default(); // conversation tier, default limits and caps
let tools: serde_json::Value = views.tool_definitions();
let prompt: String = views.system_prompt(Guide::Fit(room_in_bytes));
```

- `tool_definitions()` is a JSON list of `{ name, description, input_schema }`, one per tool
  (`view_create`, `view_update`). Add each to the request's tool list; rename `input_schema` to
  the provider's field name if it differs.
- `system_prompt(guide)` is text to add to the system prompt: when to write a view, how to use
  the two tools and their results, then the authoring guide for the tools' tier. `Guide::Full`
  is the long guide with example views (about 115 KB), `Guide::Short` the short one (about
  27 KB), `Guide::Fit(bytes)` the long one when it fits in `bytes`, else the short one. The
  text only changes with the catalog, so cache it per tier and guide.
- Keep one `ArtifactStore` per conversation, over the conversation's own storage, or a
  `MemoryStore`. The store assigns ids (`view_1`, …) and keeps every version.

## Every tool call, when the whole input is at hand

```rust
let result_json: String = views.handle(&mut store, name, input_json);
```

Send `result_json` back to the model as the call's result. A result with an `id` and a
`version` stored a view: tell the chat app (below).

## Every tool call, while it streams

Use this instead of `handle` to give the reader a live preview.

| Provider event | Call | Then |
| --- | --- | --- |
| a tool call starts, with its name | `views.begin(name)` | `None`: not a view tool, run it as usual. `Some(call)`: keep `call` by the call's id and open a preview in the chat app. |
| a piece of the call's JSON input | `call.push(delta)` | a `Progress`: for `view_create`, send `progress.appended` to the preview to append; when `progress.title`, `progress.id` or `progress.edits` is set, send `views.preview(&store, &mut call)` (title, the view to preview on, or source to set); when `progress.cut` is set, tell the app the preview stops there. |
| the call's input is complete | `views.finish(&mut store, &mut call)` | a `ToolResult`: `to_json()` goes to the model; `id` and `version` go to the chat app, or, when it stored nothing, the call was refused. |
| the person stopped the reply, the stream broke or the call timed out | `views.cancel(&store, &mut call, why)`, `why` being `Cancel::Stopped`, `Broken` or `TimedOut` | a `ToolResult` with `error: "cancelled"` and a message that says why: it goes to the model if the conversation goes on (after a break or a timeout it may write the call again); tell the chat app the call was cancelled. |

- Deltas are the provider's raw argument fragments, in order, cut anywhere (inside an escape
  or a character pair too). `push` never fails: a fragment that is not yet valid JSON shows
  what can already be read; an incomplete escape waits for the next fragment.
- `progress.appended` only ever grows the source, so the chat app passes it to
  `ViewPane::append` (or `Artifact::append`). Every prefix draws; node ids stay stable.
- An update's preview is the newest stored version with the edits read so far applied in
  order, the replacement being written included once it has begun, stopping before an edit
  that does not apply yet. Each whole edit is applied once, so a preview per delta costs one
  pass over the source. The chat app passes `preview.source` to the view's own
  `ViewPane::set_source`; untouched nodes keep their state.
- `views.preview(&store, &mut call)` is the whole picture at any time: `state` (`streaming`,
  `finished`, `cancelled`), `id` and `version` when known, `title`, `source`, `cut`, and
  `error` once the call stored nothing. While streaming, `title` is the first line, cut at 120
  characters; finishing refuses a longer title or one with more lines.
- Memory stays bounded whatever the model sends: the source and each edit are kept up to the
  source limit (`cut` says when more came; a text cut there shows nothing after the cut), an
  update preview whose edits make the source longer than the limit shows only its start, with
  `cut` set, the raw input up to six bytes per byte of it (twice
  for an update) plus 64 KiB, and text after the input's closing brace is dropped (only JSON
  whitespace may follow it). Each case is refused at finish, the long update preview unless
  later edits shorten it.
- `finish` runs the call on everything received, as `handle` does. Input that never became
  whole JSON stores nothing and answers `invalid_input`. Calling `finish` or `cancel` again
  answers the same result and runs nothing; later deltas are ignored.

## Cancelled calls

A cancelled call stores nothing. A `view_create` preview goes away (`preview.source` is
empty). A `view_update` preview goes back to the newest stored version, which is unchanged;
its result names the view and that version. The model's result is
`{ "ok": false, "error": "cancelled", "message": … }`; the message says whether the person
stopped it or it broke off or timed out.

A call that finishes but stores nothing (`invalid_input`, such as a key named twice or a
source over the limit, `too_many_views`, `conflict`, an edit that does not apply, …) is drawn
the same way: `preview.error` names the reason, a create's source is empty and an update shows
its newest stored version. The model gets the error and can try again.

## What the chat app needs to hear

One message per event, in order, tagged with the tool call's id:

1. **Preview opened**: the tool name, and for an update the view's id once `preview.id` is set
   (`progress.id`).
2. **Preview changed**: `appended` text (create) or the whole `preview.source` (update), and
   the `title` when it changed; `cut` once the input passed a limit.
3. **Stored**: the result's `id` and `version`. The app reads that version from the store, draws
   it with `ConversationHost::show` and `set_source`, and drops the preview.
4. **Cancelled**: the app removes a create's preview and shows an update's view at its stored
   version.
5. **Refused**: the call finished and stored nothing (`preview.error`). The app does what it
   does for Cancelled; the model gets the error.

Store and chat app may live in different processes: then the stored version travels with
message 3 (`store.get(id, version)` gives title and source).
