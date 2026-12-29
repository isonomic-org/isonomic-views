# Node map, IDs, patches and limits (views-ir)

## The node map

`Doc { root, nodes: BTreeMap<NodeId, Node>, next_id, diagnostics }`. Each node has a kind
(`element`, `text`, `expr`), a tag, literal `props`, expression `bindings`, text, children,
parent, source span (from its first byte to its last; inside an element, a comment directly
after the node, with no whitespace between, is part of it) and `complete` (the source for the
node has fully arrived: an element was explicitly closed, text was ended by a tag or an
expression). The map serializes to JSON with
serde and reads back equal. Reading refuses a map whose links do not hold together: a key
that differs from its node's `id`, a root, parent or child that names no node, or a child whose
`parent` is another node.

## Stable IDs

IDs are never derived from position. Each re-parse is aligned against the previous map, parent
by parent, and old IDs are carried over:

1. Children with an explicit `key` match the old child with the same tag and key.
2. Identical subtrees (same content fingerprint, old and new node both complete) match next,
   wherever they moved: as many as possible in order (a longest common subsequence; of sets
   as large, the one that leaves the most of the other siblings in order, then the earliest
   pairs, so a sibling edited into a copy of another keeps its place), then each remaining new one, in order, takes the first free identical
   old one. Identical twins therefore keep their order, and a subtree that only moved keeps its
   ID and arrives as a move, also across a fixed sibling or in a reversal.
3. The rest are aligned in order by a weighted longest common subsequence: a node the old open
   node could have grown into (it keeps the old node's finished children and text, and its
   props once the old node has children, so its opening tag was complete) scores 2; the same
   tag scores 1; different tags, or two different keys, never match. Ties go to the earliest
   pairs, so an open element keeps its ID when a same-tag sibling is added or removed before
   it. Keyed children matched in step 1 are fixed points: among matchings that score the same,
   one that does not pair the old open element across a keyed child, or with a finished child
   that finished old children of the same content can take, wins, so an open element after a
   keyed sibling keeps its ID when a sibling is added before that keyed one.
4. Anything unmatched gets a fresh ID. IDs are never reused within a document's life.

So: editing one element changes only that element; inserting a sibling does not shift the
others' IDs; and a source that only grows keeps every node it had, at its place, however the
chunks fall. (Only complete nodes count as identical because a node still being written can
equal a later sibling: `Val` streaming into `Value {x}Val` must not hand its ID to the second
text.)

## Templates

`<Define name="Metric" params="label value">…</Define>`, directly inside the root, declares a
template; an element named like it after its `Define` uses it. The builder puts the
template's content in place of each use, so validation, the runtime and the renderer see
ordinary nodes:

- Each free name in a formula of the content that is a parameter becomes what the use gives
  for it, in brackets: a quoted value is text (`label="Users"` gives `"Users"`), `{...}` is the
  formula (evaluated where the use stands), a flag is `true`, and a parameter not given is
  `null`. A name after `.`, a function name, a record key and a lambda's own parameter are left
  alone. Literal props and text are never changed.
- `<Children />` in the content stands for the children of the use, which keep the use's
  scope.
- When the content is one element (blank text aside), the use's `key` and `class` go to it,
  so a use inside `For` keeps its state per item.
- The `Define` stays in the map without its content, and draws nothing.
- A template may use templates the root defines; one that reaches itself is never expanded
  (`define-recursive`), and its uses stand for nothing. A use before its `Define` is an ordinary
  element (the catalog reports it as unknown, with a hint to move the `Define` up). A `Define`
  without a usable name, a second one of a name, or one not directly inside the root defines
  nothing (`define-name`); an attribute of a use that is not a parameter is ignored
  (`define-param`); a parameter named like a scope (`local`, `shared`, `data`, `request`,
  `event`, `form`) is `shadowed-name`. The catalog adds `define-name` for a template named
  like a component.

Expanded nodes keep the spans of the template's source, so a diagnostic points where the
template wrote the problem. IDs follow the usual alignment, so a use keeps its nodes' IDs
across unrelated edits.

## Streaming

`Artifact::append` does not re-parse the whole source. `markup::Stream` keeps the scanner's
state and scans again only from the start of the construct the previous end of the source cut
off (text, a literal body, an opening tag, or anything held back). The builder keeps, for each
open element, its node and how many of its final children it has lowered; a step lowers only
the children finished since the last step, updates the open elements (their span grows), the
span of the last finished child when a comment after it joined it, and the text still being
written, and emits patches in `diff` order. Complete subtrees are otherwise never looked at
again.

The result is exactly what a full re-parse aligned against the previous map gives, map and
patches (property tests over the corpus, random chunk sizes and tight limits). If the parser
state is not what the step expects, it falls back to that full re-parse; the one known case is
a duplicate `key` attribute that rewrites a node's key while its tag is still being written.
A source with a `<Define` is always re-parsed in full: a template changes nodes far from
where the source grows.
Edits and any change that is not text added at the end re-parse in full, then rebuild the
streaming state, so streaming can continue after them. `Artifact::full_reparses` counts every
full re-parse; `Artifact::reparse_counts` splits them by cause (`fallbacks`: a step that only
added text but fell back; `edits`: a successful `apply_edits`; `resends`: a `replace_source`
that does not only grow), and `Artifact::fallbacks` reads the first alone. `cargo xtask report`
prints the fallbacks of its stream.

A host may apply an update while a create still streams. The edits apply to the text received
so far: a `find` in text still to come is `not_found` and changes nothing, the stream going on.
Later chunks append to the edited text and continue incrementally; the map is the one a fresh
parse of the final source aligned against the previous map gives. `is_streaming()` is true
after an append and false after `create`, `replace_source`, a successful update and
`finish()`; a host whose updates should wait holds them while it is true. `finish()` says the
stream has ended: it changes neither source, map nor version, and the diagnostics stop waiting
for nodes still arriving.

A host may apply an update while a create still streams. The edits apply to the text received
so far: a `find` in text still to come is `not_found` and changes nothing, the stream going on.
Later chunks append to the edited text and continue incrementally; the map is the one a fresh
parse of the final source aligned against the previous map gives. `is_streaming()` is true
after an append and false after `create`, `replace_source`, a successful update and
`finish()`; a host whose updates should wait holds them while it is true. `finish()` says the
stream has ended: it changes neither source, map nor version, and the diagnostics stop waiting
for nodes still arriving.

## Patches

`insert`, `remove`, `move`, `set_prop`, `set_text`, plus `set_meta` (span and completeness,
not visible). `diff(old, new)` emits removes first (only the top of each removed subtree), then
in new document order: inserts, moves and prop or text changes. A removed subtree that still
holds a node of the new map (an unwrapped child) is removed last, after that node moved out.
The `index` of an insert or move is read against the child list as it stands when the patch is
applied: it puts the node right after its previous sibling of the new map (first when it has
none), so the patches replay in order to the new child order. Moves are minimal: siblings on
a longest increasing subsequence of old positions do not move. `apply(doc, patches)` replays
them and ignores a patch that names an unknown node, an unknown parent, or (for a move) a
parent inside the moved node; tests check `apply(old, diff(old, new)) == new` across streaming and random edits.

## Limits

`Limits` (defaults): 2,000 nodes, depth 32, 256 KB source, 16 KB per text, 500 list items,
100,000 expression steps, 10,000 elements and 50 ms render time per frame, and for stored state
50,000 values and 1 MB of text per scope and 500 fields per record. The builder enforces nodes,
depth, source and text by cutting, with `limit-*` diagnostics; the runtime enforces list, steps
and the state limits; the renderer enforces elements and render time. A pass over a host list
of 10,000 items (`sum(data.orders, o => o.total)`, three steps an item) fits the step limit.
The element count makes a cut the same on every machine; the time, 50 ms unless the host sets
another with `Limits::with_max_render_us`, is only a guard against a frame that would hold the
app up. Limits saved without `max_render_elements` or the state
limits read with their defaults. `Limits` is `#[non_exhaustive]`: a host starts from
`Limits::default()` and sets what it changes with one `with_<field>` setter per field
(`Limits::default().with_max_nodes(500).with_max_render_us(8_000)`).

Every limit a host may tune is a field of `Limits`, read from there and never from a constant:
besides the above, 20,000 records read by one `Chart` (`max_chart_records`; a chart thins
what it reads to what it can draw), 3 notifications per action list (`max_notices`), 240 characters of a
notification or question (`max_notice_chars`) and 40 of a question's title or button
(`max_label_chars`), 16 host requests waiting at once (`max_waiting`), 16 timers
(`max_timers`), a shortest timer period of 100 ms (`min_timer_ms`, a floor: less reads as
100), 8 MB per image (`max_image_bytes`), 500 fields per form (`max_form_fields`), 16 inline
tags nested in a run (`max_inline_depth`), and the rate caps: in any 10 s of host time
(`rate_window_ms`) a view shows at most 6 notifications, puts at most 3 questions and starts
at most 20 host requests (`query`, `call`, `open`). The public constants (`MAX_NOTICES`,
`MAX_TIMERS`, ...) are these defaults. The stored form reads with `#[serde(default)]`: an
empty object is the defaults, a partial one fills the rest, and a field it does not know is
ignored. Two depths are not in `Limits` because they guard the stack: the scanner's 128 open
tags and the formula parser's 48 nested brackets; `max_depth` is the nesting a host lowers.

A diagnostic that reports a limit carries its kind, `Diagnostic::limit` (a `LimitKind`:
`nodes`, `depth`, `source`, `text`, `list`, `steps`, `state`, `render`, `timers`, `rate`),
written as `"limit"` in its stored form, so a host matches on the kind instead of reading
codes or messages. Codes that name one kind set it themselves; the generic `limit` code says
`render` for a cut frame and `timers` for a timer past the cap, and `expr-eval` says `steps`,
`list` or `text` when a formula ran out of steps or grew too long. Other diagnostics have none.
While streaming, `Artifact::append` keeps no more source than
the limit: the rest of the stream is dropped (counted by `dropped()`), later chunks return no
patches, and the map says `limit-source` as a build of the whole stream would.
`apply_edits` after a cut edits the text that was kept and keeps the cut, its `limit-source`
now running from the new end of the source; `replace_source` ends the cut.
`apply_edits_prefix(source, edits)` matches edits as `apply_edits` does but applies them only
as far as each matches once, answering the text and how many applied: a live preview of
edits that are still arriving.

## Diagnostics

A `Diagnostic` is `{ code, severity, message, span, node, hint, limit }`; `span` is in bytes of the
source. `Diagnostic::position(src)` and `end_position(src)` give a `Position { line, column }`
(both 1-based; columns count characters, so multi-byte text is one column per character; `\n`,
`\r\n` and a lone `\r` each end one line; an offset inside a character, inside a `\r\n` or
past the end is moved back to the nearest place before it). `position(src, offset)` does the
same for any offset.

Spans are well formed on every map: start no later than end, on character boundaries, inside
the source, also at the end of a partial stream and after an edit; `limit-source` alone runs
past the kept source, to the end of the stream. No diagnostic names a node the map no longer
holds.

`cap(list)` keeps a list readable when one mistake repeats. Of one code and severity, up to
`MAX_PER_CODE` (10) diagnostics are left as they are. Of more, a diagnostic with the same code,
severity, message and hint as an earlier one is left out and the earlier one's message ends
`(and N more like it)`; if more than 10 still remain, the first 9 are kept and the last says
`and N more like these`, with the span and node of the first one it stands for. Order is kept,
errors and warnings are counted apart, and capping twice changes nothing. The validator and
`Runtime::diagnostics` return capped lists.

`CODES` lists every code the engine reports, with its meaning. The list is stable: codes are
added, never renamed or given another meaning. Tests check that every code the parser, the
builder, the validator and the runtime emit is in it, and that this page and the authoring
guide list all of them.

| Code | Meaning |
|---|---|
| `action` | an action failed when it ran (a bad path, a value of the wrong kind, a refusal) |
| `bad-action` | an event prop holds something that is not a known action with the right arguments |
| `bad-attribute` | a character in a tag that starts no attribute |
| `bad-bind` | bind names something that is not writable local or shared state |
| `bad-class` | a class word that is not an allowed utility |
| `bad-value` | a literal outside its prop's type, range or options; an icon, tone or palette word from an expression outside its set; or chart records that cannot be drawn |
| `bare-text` | text directly inside a container; wrap it in <Text> |
| `define-name` | a <Define> without a usable name, defined twice, or not directly inside <View> |
| `define-param` | a template is used with an attribute that is not one of its parameters |
| `define-recursive` | a template uses itself, directly or through another, so it is never expanded |
| `duplicate-attribute` | an attribute set twice on one tag; the last one wins |
| `duplicate-key` | rows of a For repeat a key, or two tabs or two written options share a value |
| `else-without-if` | an <Else> that does not follow an <If> or an <Else when=...> |
| `empty` | the view has no root element |
| `empty-expression` | an empty { } in text |
| `expr-eval` | an expression failed when it was evaluated |
| `expr-syntax` | an expression that does not parse |
| `extra-root` | an element after the root element; it is ignored |
| `field-without-label` | a form field with no label; a screen reader names it only by its kind |
| `gate-component` | a component that approves, permits or confirms for a person; no view may draw a gate |
| `heading-skip` | a heading more than one level below the heading before it |
| `host-denied` | the host refused or failed a request for data, an image, a slot or a call |
| `icon-button-without-label` | a button that shows only an icon and has no name; give it a label, a word or a Tooltip |
| `ignored-prop` | a prop or class word with no effect, as a child or another prop takes its place; it is ignored |
| `invalid-child` | a child its parent does not accept |
| `limit` | more of something than the runtime allows, such as timers; the rest does not run |
| `limit-depth` | nesting deeper than the depth limit is dropped |
| `limit-file` | a file the host gave that a file input does not take: of another type, too large or one too many |
| `limit-image` | an image too large or cut short to draw safely; a placeholder takes its place |
| `limit-list` | a list longer than the list limit; only the first items are shown |
| `limit-nodes` | more nodes than the node limit; the rest is dropped |
| `limit-rate` | more notifications, questions or host requests in the rate window than a view may make; this one is skipped |
| `limit-source` | a source longer than the source limit; the rest is ignored |
| `limit-state` | a write that would take stored state past a size limit; nothing is stored |
| `limit-text` | a text longer than the text limit is cut |
| `literal-required` | a prop that must be written as a literal was written as an expression |
| `misplaced` | a component outside the parent it must be in, or inside one it may not be in |
| `missing-prop` | a required prop is missing |
| `missing-version` | the root does not declare a catalog version |
| `nested-view` | a <View> that is not the root |
| `outside-root` | text or an expression outside the root element; it is ignored |
| `outside-tier` | a component the host's tier does not admit, such as an agent component outside a conversation |
| `random-outside-action` | random(), randomInt() or shuffle() in a formula the view shows; they only work in an action |
| `repaired` | a safe repair was made to the source before it was read; the message says which |
| `root-not-view` | the root element is not <View> |
| `secret-in-shared` | a password field bound to shared state, which everyone sharing the view sees |
| `shadowed-name` | a loop item, loop index or lambda parameter named like a scope or event; it hides that name there |
| `stray-close` | a closing tag with no matching open tag |
| `stray-lt` | a '<' in text that starts no tag |
| `too-deep` | nesting deeper than the parser reads; the rest is ignored |
| `unclosed-tag` | an element the source never closes |
| `unkeyed-list` | a loop over a worked-out list whose rows keep state has no key; a row's state stays at its place |
| `unknown-component` | a tag that is not in the catalog |
| `unknown-function` | a call to a function that does not exist |
| `unknown-markup` | markup the parser reads but this engine does not; it is ignored |
| `unknown-name` | a name that is no scope or variable in reach |
| `unknown-prop` | a prop the component does not have; it is ignored |
| `unquoted-value` | an attribute value without quotes or braces |
| `unsupported-version` | the view declares a catalog version this host does not support |
| `url-not-allowed` | a URL or path where only a name the host resolves is allowed |
| `view-action` | a fault in the actions a view declares; it declares none until it is fixed |
| `watch-loop` | watchers kept changing each other's values; the last one to run was stopped |
| `wrong-bracket` | an expression closed by the wrong bracket; it is ignored |
