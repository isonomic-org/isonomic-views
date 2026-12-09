# Node map, IDs, patches and limits (views-ir)

## The node map

`Doc { root, nodes: BTreeMap<NodeId, Node>, next_id, diagnostics }`. Each node has a kind
(`element`, `text`, `expr`), a tag, literal `props`, expression `bindings`, text, children,
parent, source span and `complete` (the source for the node has fully arrived: an element was
explicitly closed, text was ended by a tag or an expression). The map serializes to JSON with
serde and reads back equal. Reading refuses a map whose links do not hold together: a key
that differs from its node's `id`, a root, parent or child that names no node, or a child whose
`parent` is another node.

## Stable IDs

IDs are never derived from position. Each re-parse is aligned against the previous map, parent
by parent, and old IDs are carried over:

1. Children with an explicit `key` match the old child with the same tag and key.
2. The rest are aligned in order by a weighted longest common subsequence: an identical subtree
   (same content fingerprint, old and new node both complete) scores 3; a node the old open
   node could have grown into (it keeps the old node's finished children and text, and its
   props once the old node has children, so its opening tag was complete) scores 2; the same
   tag scores 1; different tags, or two different keys, never match. Ties go to the earliest
   pairs, so an open element keeps its ID when a same-tag sibling is added or removed before
   it. Keyed children matched in step 1 are fixed points: among matchings that score the same,
   one that does not pair the old open element across a keyed child, or with a finished child
   that finished old children of the same content can take, wins, so an open element after a
   keyed sibling keeps its ID when a sibling is added before that keyed one.
3. Identical subtrees that moved out of order are matched afterwards (they become moves).
4. Anything unmatched gets a fresh ID. IDs are never reused within a document's life.

So: editing one element changes only that element; inserting a sibling does not shift the
others' IDs; and a source that only grows keeps every node it had, at its place, however the
chunks fall. (Only complete nodes count as identical because a node still being written can
equal a later sibling: `Val` streaming into `Value {x}Val` must not hand its ID to the second
text.)

## Streaming

`Artifact::append` does not re-parse the whole source. `markup::Stream` keeps the scanner's
state and scans again only from the start of the construct the previous end of the source cut
off (text, a literal body, an opening tag, or anything held back). The builder keeps, for each
open element, its node and how many of its final children it has lowered; a step lowers only
the children finished since the last step, updates the open elements (their span grows) and
the text still being written, and emits patches in `diff` order. Complete subtrees are never
looked at again.

The result is exactly what a full re-parse aligned against the previous map gives, map and
patches (property tests over the corpus, random chunk sizes and tight limits). If the parser
state is not what the step expects, it falls back to that full re-parse; the one known case is
a duplicate `key` attribute that rewrites a node's key while its tag is still being written.
Edits and any change that is not text added at the end re-parse in full, then rebuild the
streaming state, so streaming can continue after them.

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
100,000 expression steps, 10,000 elements and 50 ms render time per frame. The builder
enforces nodes, depth, source and text by cutting, with `limit-*` diagnostics; the runtime
enforces list and steps; the renderer enforces elements and render time. A pass over a host
list of 10,000 items (`sum(data.orders, o => o.total)`, three steps an item) fits the step
limit. The element count makes a cut the same on every machine; the time is only a guard
against a frame that would hold the app up. Limits saved without `max_render_elements` read
with its default.
While streaming, `Artifact::append` keeps no more source than
the limit: the rest of the stream is dropped (counted by `dropped()`), later chunks return no
patches, and the map says `limit-source` as a build of the whole stream would.
`apply_edits` after a cut edits the text that was kept and keeps the cut, its `limit-source`
now running from the new end of the source; `replace_source` ends the cut.
