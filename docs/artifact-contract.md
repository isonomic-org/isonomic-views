# Artifact contract

How a conversation creates and updates a view. The tools themselves are built in
`views-artifacts`: `ViewTools` decodes a call, applies it, validates the result with
`views_catalog::validate_artifact` and keeps every version in an `ArtifactStore`. The host
supplies the store and draws a stored version with `views_ir::Artifact` and
`views_gpui::ViewPane`.

An artifact's media type is `application/vnd.isonomic.view` (`views_artifacts::MEDIA_TYPE`);
its body is the view's source. Every version is kept whole and never changed, so a choice or an
answer that names a version can always be read back.

## Model-facing operations

The assistant writes views through two tool calls. Both carry markup, never a node map.

### `view_create`

```json
{ "title": "Seat cost calculator", "source": "<View version=\"0.1\" ...>...</View>" }
```

- `source` streams. The harness feeds the call's raw argument fragments to a
  `views_artifacts::ToolStream` (`ViewProducer::begin`, `push`); each fragment gives the source
  text it completed (`Progress::appended`), which the host feeds to `Artifact::append`, applying
  the returned patches to the pane in the same frame. Any prefix renders: the valid part paints,
  incomplete constructs are held back, open tags are closed. Escapes cut between fragments wait
  for their end. Source past the source limit is not shown (`Progress::cut`, `Preview::cut`)
  and the finished call is refused.
- When the call finishes (`ViewProducer::finish`), the document is validated and stored, and
  the result goes to the model (see Results).
- The artifact ID is assigned by the host and returned in the result.

### `view_update`

```json
{ "id": "art_123", "edits": [ { "find": "max={500}", "replace": "max={1000}" } ] }
```

- Edits apply in order. Each `find` must occur exactly once in the source as it stands after
  the previous edits; the match is exact, including whitespace, and overlapping places count
  (`aa` occurs twice in `aaa`).
- All or nothing: if any edit fails, nothing changes and the error names the edit's index.
- The new source is re-parsed and aligned to the old node map; untouched nodes keep their IDs,
  so their component state (scroll, focus, input text, local state) survives. Only the
  resulting minimal patches reach the renderer.
- `local` and `shared` values are kept. New fields in `<View local={{...}}>` or
  `shared={{...}}` are added with their starting value, also inside records the state already
  holds; existing values are not reset, null included.
- While the edits stream, the preview is the newest stored version with the edits read so far
  applied in order, the replacement being written included once it has begun, stopping before
  an edit that does not apply (`ViewProducer::preview`, matching as `views_ir::apply_edits_prefix`
  does). Nothing is stored until the call finishes. A preview shown on the view's live pane
  (`set_source`) can add the new state fields of the edited `local` and `shared` values; a
  cancelled or refused call does not take them away.
- Large rewrites are allowed but discouraged: a model should prefer several small edits.
  Replacing the whole source is `Artifact::replace_source` and still keeps matching IDs.

## Results returned to the model

```json
{
  "ok": false,
  "id": "art_123",
  "version": 7,
  "catalog": "0.1",
  "diagnostics": [
    { "code": "unknown-prop", "severity": "warning", "message": "<Slider> has no prop 'maxx'; it is ignored",
      "span": { "start": 120, "end": 168 }, "node": 9, "hint": "did you mean 'max'?" }
  ]
}
```

- `ok` is false when any diagnostic is an `error`. Warnings do not block rendering.
- Spans are byte offsets into the current source. `hint` is present when the fix is clear.
- An update that fails returns `{ "ok": false, "error": "not_found" | "ambiguous" | "empty" |
  "too_large", "index": n, "count": n? }` and the unchanged version.
- A call that stores nothing for another reason returns `ok: false`, an `error` and a
  `message`: `invalid_input` (with `field`, such as `edits[2].find`), `unknown_tool`,
  `unknown_artifact`, `too_many_views`, `too_many_versions` (with the unchanged version),
  `conflict`, `unavailable` (the store refused) or `cancelled`.
- A call stopped before it finished (`ViewProducer::cancel` with a `Cancel` reason: the person
  stopped the reply, the stream broke, the call timed out) stores nothing and answers
  `error: "cancelled"` with a message that says which, so the model knows whether to write it
  again; an update whose id was read names the view and its unchanged newest version. A new
  view's preview is removed; an updated view shows that version again. A call refused when it
  finishes is drawn the same way (`Preview::error`). Finishing or cancelling twice answers the
  same result.
- Input that is not whole JSON when the call finishes is `invalid_input` with an empty
  `field`; an empty input reads as `{}`. An object that names a key twice is `invalid_input`
  with `field` the key's path (`source`, `edits[1].find`), so a preview can never show a value
  other than the one that would be stored. An input over six bytes per byte of the source
  limit (twice that for `view_update`) plus 64 KiB is `invalid_input` before it is read; a
  streamed call stops keeping it at that size.
- `ToolResult::summary` gives one plain sentence for a log or a reader that cannot draw views.

## Inputs and caps

- Inputs are closed objects (an unknown field is `invalid_input`). `title` is one line of 1 to
  120 characters; `source`, each `find` and each `replace` at most the source limit (256 KB by
  default; `ViewTools::specs` puts it in the schemas); an `id` at most 64 characters; 1 to 64
  edits per update. A `find` may not be empty.
- A conversation holds at most 16 views and 50 versions of each (`Caps`). The title is set by
  `view_create` and kept by every update.
- The model repairs by issuing `view_update` with edits that address the diagnostics.

## What the model is told

`ViewProducer::system_prompt(guide)` gives the whole text: how to use the two tools and read
their results, then the authoring guide for the tools' tier, long (`Guide::Full`, with the
corpus examples built in), short (`Guide::Short`, plus the tier's section) or whichever fits a
byte budget (`Guide::Fit`). `ViewProducer::tool_definitions` gives the tools as JSON
(`{ name, description, input_schema }`), and `ViewProducer::handle` runs a call from JSON text
to JSON text. The steps for a harness are in [producing-views.md](producing-views.md).

The system prompt for a view-capable assistant includes the generated authoring guide
(`views_catalog::authoring_guide`, or `target/generated/authoring-guide.txt` from `cargo
xtask guide`). It names every component, prop, function, action, token and limit, and
includes corpus examples. The JSON Schema (`views_catalog::json_schema`, or
`target/generated/catalog.schema.json`) describes the same catalog for tools that want
structure. `docs/generated.sha256` has the digest of each file the catalog generates now.

## The conversation tier and view actions

The tools check a view against the catalog's conversation tier: the base catalog, the agent
components `StepTrail`, `RecommendationCard` and `ResultCarousel`, and `actions` on `<View>`.
No tier admits a gate (`gate-component`). A view declares on its root what it may send back;
a press that runs `call(name, values)` for a declared action sends it to the conversation, where
it becomes the reader's next message. The rules are in
[spec/catalog-tiers.md](spec/catalog-tiers.md).

## Host obligations

- Implement `views_artifacts::ArtifactStore` over the conversation's own storage, or use
  `MemoryStore`. The store assigns ids, unique within the conversation, and refuses a version
  that is not one after the newest (`StoreError::Conflict`).

- Provide a `Host`. The default denies everything; grant `data`, `query`, `call`, `open` and
  `image` per view according to the user's settings, and log every grant.
- Draw a view of the conversation with `views_artifacts::ConversationHost` over that host, and
  implement `Conversation`: attach the reader's action token to each `SentAction` while the
  press is handled, and send it as a message whose data block is `SentAction::to_json` and whose
  visible text is its `text`. Call `show` with each new version.
- A view may hand out text from a press of the reader: `copy`, `download` and `print` reach
  the wrapped host (`Host::copy`, `Host::download`, `Host::print`), and `FileInput` asks it for
  files (`Host::pick_files`). `ask(text, context?)` sends a message as the reader through
  `Conversation::ask` with a `SentMessage` (`view`, `version`, `text`, `context`, `act`); the
  default refuses. One press sends one action or one message. Show a message built from data
  to the reader before it is sent.
- Provide one `SharedStore` per artifact, shared by all its viewers.
- Keep `local` state per viewer and discard it when the viewer closes the view.
- Never fetch a URL on a view's behalf. Views cannot name URLs; images come only from assets
  the host resolves.
