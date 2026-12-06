# Strategy: behaviour (V-076 to V-090)

References: [../references/08-behaviour.md](../references/08-behaviour.md). Tests:
[../qa/08-behaviour.md](../qa/08-behaviour.md).

## Order

1. Harden actions and branches (V-076 to V-081): error rule, keyed instances.
2. Events: focus, blur, keys, hover (V-082), the last part of step 3 in `docs/parity.md`.
3. Text functions (V-088).
4. `Define`, `Pages`, reorder, saved scope (step 8).
5. `copy`, `download`, transitions, locale (steps 9 and 10).

## V-076, V-077 Events and actions

- **State the error rule**: an action that fails (a bad path at run time, a refused host
  request, a size limit) stops the list; writes already made stay; one diagnostic names the
  action's index. Today a failed request drops the rest; make every failure do the same and
  test it per action.
- **One press** (R-08-01): every `onClick` goes through the library's pressable, so press,
  drag off and release never fires, and keyboard activation is the same event. Links in
  sentences (`inline.rs`) are the one hand-made press; give them the same rule and a
  keyboard path (V-094).
- **New list actions**, needed by V-070 and V-083 and cheap in `actions.rs`:
  `insert(path, index, item)`, `move(path, from, to)`, `update(path, x => ...)` (a pure
  lambda over the old value, so `update(shared.n, n => n + 1)` is safe under shared state
  where `set(shared.n, shared.n + 1)` is a race).
- **Double submit**: a button whose list holds a request that is still waiting should be
  inert until it settles when `busy` is set on the button; the default stays "newer replaces
  older". `Button busy={request.save.pending}` draws the library's loading look.
- **Do not** add `eval`, dynamic action names or actions as values. Lists stay static so
  the validator sees every host request a view can make.

## V-078 `onLoad`, V-079 `Timer`

- `onLoad` is right as it is. Add `onShow` only if `Pages` needs it (per page, V-085).
- **Timer**: clamp time moving backwards (V-012); state that a paused timer (`running`
  false then true) starts a fresh period; add `after(seconds, actions)` as sugar for a
  one-shot timer started by an action, counted against the 16-timer limit, keeping its
  list's standing (a reader-started `after` stays reader-started only if no frame boundary
  is crossed; otherwise it is an `onTick` list: no `call`, no `open`). That last rule keeps
  "nobody pressed anything" true for delayed work.
- A hidden window: the renderer stops asking for frames; on return a late timer fires once
  (already the rule). Test it with the fixture clock.

## V-080 `If`, `For`; V-081 `Else`

- **Keyed instances** (strategy V-002): `key` on `For` (`<For each={rows} key={item.id}>`),
  not on the child, so the loop knows the key before it expands. Instance identity is then
  `(node ID, key value)`; duplicates fall back to index for the later ones with a
  diagnostic.
- **Keep state of hidden branches, optionally**: `If keep` keeps renderer state of the
  hidden subtree (typed drafts) for the life of the node, at a cost counted against the node
  limit. Default stays "dropped", which is what every reference does (R-08-11).
- **Truthiness** is decided once in views-expr (strategy V-004) and used by `If`, `Else
  when`, `filter` and `count`.
- **Virtualization** (V-111): a `For` directly inside a `ScrollArea` with more than about
  50 instances renders through the library's virtual list (R-07-30), using the instance key.
  Rows must be measured, not assumed uniform. This is the fix for the 2,000-node frame time
  (V-097), so it belongs with step 6 of the order of work.

## V-082 Key, focus, blur, hover

- **Focus and blur**: `onFocus`, `onBlur` on every control. `onBlur` gets the value as
  `event`. This unlocks validate-on-leave for `Form` (V-047).
- **Keys**: `onKey` on `View`, `Card`, `Dialog`, `Popover` and controls, as a record of
  keystroke to actions: `onKey={{ "cmd-k": set(local.search, true), "escape": ... }}`. The
  keystroke grammar is the framework's (R-08-14), validated against a fixed list of keys
  and modifiers; a platform or host-reserved chord is `bad-value` at validation and loses to
  the host at run time. Dispatch follows the focus path from the focused node up to `View`;
  a focused text field keeps printable keys and editing keys, so only chords with a
  modifier, Escape and Enter reach `onKey` from inside a field. Key lists have reader
  standing.
- **Hover**: `hover={local.h}` writes true and false on enter and leave; no per-move event
  (never 60 writes a second). `onHover` is not offered. Hover has no standing: a list
  started by hover cannot `call` or `open`.
- **Double click**: `onDoubleClick` on `Card`, table rows and list items only.
- **Where**: catalog entries; `actions.rs` unchanged; the renderer registers handlers
  through the library's focus and key APIs; `Kbd` and `MenuItem shortcut` show the same
  grammar.

## V-083 Drag and drop, reorder

- **Reorder first**: `<For each={shared.items} key={item.id} reorder>` over a stored list.
  A drag handle component (`<DragHandle />`) inside the row starts the drag; the engine
  shows the drop line and performs `move(path, from, to)` on drop. `onReorder` runs after
  with `{from, to}`.
- **Keyboard** (R-08-17, R-08-20): Space on the handle picks up, arrows move, Space drops,
  Escape cancels; each step is announced (V-094).
- **Between lists**: `group="cards"` on two reorderable loops; a drop into another list is
  `remove` plus `insert`, in one undo step (V-016).
- **`onDrop`** on any container with `accept="name"`, event `{item, from}`. Files are V-052.
- **Not on derived lists**: `reorder` on a `For` over `filter(...)` is `bad-value`.
- The library has drag support and auto-scroll (R-08-21); the engine's part is the state
  change and identity.

## V-084 `Define`

- ```xml
  <Define name="PriceRow" params="label amount">
    <Row><Text>{label}</Text><Spacer /><Text>{currency(amount)}</Text></Row>
  </Define>
  <PriceRow label="Seats" amount={shared.seats * 49} />
  ```
- **Expansion in views-ir**, not the renderer: a use site expands to a copy of the body
  whose nodes get IDs derived from `(definition node ID, use-site node ID)` through a
  stable pairing table, so IDs stay stable when either changes elsewhere (rule 2).
- Params are read-only names in scope like loop variables; a param bound to a state path
  (`amount={shared.x}`) stays writable through `bind={amount}` the way `item` is.
- Children: `<Children />` inside the definition places the use site's children.
- No recursion (a definition that uses itself is `bad-value`); expansions count against the
  node and depth limits; names must be capitalised and must not shadow the catalog.
- While streaming, a use before its definition renders the unknown-tag placeholder until
  the definition is complete.

## V-085 `Pages`

- `<Pages bind={local.page}>` with `<Page name="list">` children; actions `go(name)` and
  `back()`; a history stack per `Pages` in renderer state (not in `local`, so undo and
  shared state are unaffected); scroll position kept per page; only the current page is
  built (timers in others stop, as with tabs). Maps to the library's navigation stack
  (R-08-26). Host back gesture: `Host::back_stack(depth)` optional, deny by default.

## V-086 `copy()`, `download()`, print

- `copy(text)`: reader standing only; `Host::copy` denies by default; text cut at the text
  limit. `download(name, text, kind?)`: `Host::save` with a suggested name (never a path)
  and a kind from a fixed list (text, csv, json). Print and export are V-096. `Code` gets
  its copy button through the same host method.

## V-087 Transitions

- **No markup** (R-08-29): the engine animates from what it already knows.
  - inserts and removes under `If`, `Else` and `For`: the library's presence (R-08-30) with
    the default enter and leave tokens;
  - moves in a keyed `For`: position animation;
  - `Progress`, `Stat` numbers and chart marks: value animation (R-07-18's rolling number);
  - accordion, dialog, popover, sheet: the library's own.
- One switch: `motion="none"` on `View` or any container. Reduced motion (V-095) and
  headless capture force it. Streaming inserts fade but never slide (content arriving
  should not move what is being read).
- A leaving subtree is not interactive and is not in the node map; it is drawn from the
  last frame's elements, so rule 2 is untouched.

## V-088 Text functions

- `title(text)`: capitalise each word; `capitalize(text)`: first letter only.
- `match(text, pattern)`: a bounded pattern language, not regular expressions: literals,
  `?` (one character), `*` (any run), `#` (a digit), character sets `[abc]`, anchors
  implied. Linear time, counted in steps. Returns true or false. Enough for "looks like a
  phone number" and safe by construction (R-01-22's rule: no unbounded work).
- Also wanted by the corpus: `truncate(text, n)`, `lines(text)`, `words(text)`,
  `initials(name)`, `slug(text)`.
- Every function: characters not bytes, null in gives null, size checked before building;
  one table test per function (R-08-32).

## V-089, V-090 Dates and locale

- Keep the date value as days; add a time-of-day helper only with `TimePicker` (V-050).
- **Locale**: `Host::locale()` gives `{ language, region, hour12, first_weekday, zone }`,
  deny by default (then English and the reader's offset as today). Number, currency and
  date patterns come from a compact table for a fixed list of locales built into views-expr
  as data (no file access, rule 3); unknown locales fall back to English. `plural` takes
  the locale's categories. `relative(t)` depends on `$clock` and recomputes at the next
  threshold only (the runtime asks for a frame then, like a timer).
- **Zones by name** need zone data; keep it in the host: `Host::time` already gives the
  offset, extend it with the offset at a given instant (`Host::offset_at(seconds)`), so the
  engine never ships zone tables.
