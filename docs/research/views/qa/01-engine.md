# QA plan: engine, part 1 (V-001 to V-007)

Part 2 (V-008 to V-016) is [01-engine-b.md](01-engine-b.md). Conventions for every QA file
are in [README.md](README.md).

Fixtures used below: `MIN` is `<View version="0.1"><Text>Hi</Text></View>`; `CALC` is
`corpus/seat-cost-calculator.view`; `TODO` is `corpus/todo-list.view`.

## V-001 Parser that never fails

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-001-01 | P | For every corpus view and every byte offset `n`, `parse(src[..n])` (cut on a character boundary and also inside a multi-byte character, lossily decoded). | Returns a tree; no panic; diagnostics have spans inside `0..n`. |
| Q-001-02 | U | `parse("<View version=\"0.1\"><Sli")`. | Root has no `Sli` child; no diagnostic for the partial name. |
| Q-001-03 | U | `parse("<Slider min={1} max={50")`. | `Slider` exists with `min`; no `max` prop; nothing reported for `max`. |
| Q-001-04 | U | `parse("<Text>Total: {curr")`. | `Text` has the text `Total:` marked not complete; no expression child. |
| Q-001-05 | U | `parse("<Text>a</Te")`. | `Text` stays open, closed at the end with `unclosed-tag` (warning). |
| Q-001-06 | U | `parse("<Text>a<!")` and `parse("<Text>a<!-")`. | Text `a`; nothing shown for the held-back comment start. |
| Q-001-07 | U | `parse("<Text>a<!-- never ends")`. | Text `a`; the comment swallows the rest; one warning. |
| Q-001-08 | U | `parse("<Col><Row><Text>a</Col>")`. | `Col` closes `Row` and `Text`; two `unclosed-tag` diagnostics with spans of the open tags. |
| Q-001-09 | U | `parse("</Row><Text>a</Text>")`. | `stray-close` on bytes 0..6; `Text` parsed. |
| Q-001-10 | U | `parse("<Text a=1>x</Text>")`. | `unquoted-value`; the element still exists. |
| Q-001-11 | U | `parse("<Text a=\"1\" a=\"2\">x</Text>")`. | `duplicate-attribute`; the documented winner (first or last) is asserted. |
| Q-001-12 | U | `parse("<Text>1 < 2</Text>")`. | `stray-lt`; text reads `1 < 2`. |
| Q-001-13 | U | `parse("<Text>{}</Text>")`. | `empty-expression`; no child. |
| Q-001-14 | U | Attribute `label={"a}b"}` and `label={f({a: [1, {b: "}"}]})}`. | One expression each, whole; braces inside strings and nested brackets do not end it. |
| Q-001-15 | U | Attribute `local={{ tab: "a" }}`. | A record literal expression `{ tab: "a" }`. |
| Q-001-16 | U | Text `a   \n   b`, text `  a  `, and `<Row> <Text>a</Text> <Text>b</Text> </Row>`. | `a b`; `a` with one boundary space each side kept where a sibling follows; no text nodes between the two `Text`. |
| Q-001-17 | U | Each entity `&lt; &gt; &amp; &quot; &apos; &lbrace; &rbrace; &nbsp;`; then `&bogus;` and `&amp` at the end of input. | Decoded; unknown stays literal; a partial entity at the end is held back or literal as specified. |
| Q-001-18 | U | 129 nested `<Col>`. | Nesting past 128 ignored with `too-deep`; no stack overflow. |
| Q-001-19 | U | 256 KB of `<`; 256 KB of `{`; 256 KB of `</a>`; 100,000 attributes on one tag. | Returns in linear time (assert under a generous bound of scanned bytes, not wall time); no panic. |
| Q-001-20 | U | Input with a byte-order mark, CR LF line ends, a NUL byte, a lone surrogate replaced on decode. | A tree; the mark and CR are not text; NUL does not end parsing. |
| Q-001-21 | U | Tag names `<a-b>`, `<1a>`, `<A.b>`, `< Text>`; attribute `=x`. | Each is a diagnostic or a tag per the grammar; never a panic. |
| Q-001-22 | F | Fuzz `parse` and chunked `Stream` for 24 hours seeded with the corpus. | No panic, no mismatch with `parse(whole)`. |

## V-002 Stable node IDs

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-002-01 | P | Feed each corpus view in random chunks; record every node's ID when first seen. | No ID ever changes; no ID is reused. |
| Q-002-02 | U | `CALC`; change `min={1}` to `min={5}` on the slider. | Only that node gets `set_prop`; every ID equal. |
| Q-002-03 | U | Insert a `<Text>` before the slider. | New ID for the text; slider and all others keep theirs. |
| Q-002-04 | U | Three identical `<Text>x</Text>` siblings; delete the first. | Two IDs survive; the removed ID is the first one's or documented otherwise; no ID is reused. |
| Q-002-05 | U | Children A, B with `key="a"`, `key="b"`; swap them in the source. | Same IDs; one `move`. |
| Q-002-06 | U | Two children with the same `key`. | A diagnostic; IDs stable across a re-parse of the same source. |
| Q-002-07 | U | Stream `<Text>Val` then `ue {x}</Text><Text>Val</Text>`. | The first text keeps its ID; the second `Val` gets a fresh one. |
| Q-002-08 | U | Change a child's tag (`Text` to `Heading`) in place. | Fresh ID (different tags never match). |
| Q-002-09 | U | Wrap the slider in `<Row>...</Row>`. | Today: the slider gets a fresh ID (recorded as the gap). After strategy V-002 step 1: same ID. |
| Q-002-10 | UI | `TODO`: type into the new-item field, then apply an edit that changes the heading text. | The field keeps its text, caret and focus. |
| Q-002-11 | UI | Open the second accordion section in `corpus/faq.view`, then append a new `Section` by streaming. | The second section stays open; the new one is closed. |
| Q-002-12 | UI | Focus the second row's checkbox in `TODO`; an action removes the first row. | Focus stays on the same item (now first). Record the result for a derived list (`filter`) as the keyed-instance gap. |

## V-003 Incremental re-parse

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-003-01 | P | For each corpus view and chunk sizes 1, 2, 7, 64 and random: `append` each chunk. | After each step the map and the patch list equal those of a full re-parse aligned with the previous map. |
| Q-003-02 | P | Same under tight limits (50 nodes, depth 4, 1 KB source). | Equal; `limit-*` diagnostics equal. |
| Q-003-03 | U | Chunk boundaries inside `&am|p;`, `"a|b"`, `{a + |b}`, `</Te|xt>`, `<!-|-`. | Same tree as unsplit. |
| Q-003-04 | U | `append("")`. | No patches; no change. |
| Q-003-05 | U | Stream half, `apply_edits` on the settled part, stream the rest. | Final map equals `parse(final source)` aligned; streaming state was rebuilt. |
| Q-003-06 | U | The duplicate-`key` case from `docs/spec/ir.md`. | Falls back to a full re-parse; result correct; fallback counted. |
| Q-003-07 | U | 256 KB document in 64-byte chunks with a scanned-bytes counter. | Scanned bytes at most twice the source plus chunks times the longest construct. |
| Q-003-08 | UI | Playground "Replay as a stream" on `corpus/sales-dashboard.view` with the frame counter on. | No frame over the render budget notice; nothing already drawn moves except to make room below or beside new content. |

## V-004 Expressions

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-004-01 | U | Precedence: `1 + 2 * 3`, `!a && b`, `a ?? b || c`, `a ? b : c ? d : e`, `-2 * -3`, `1 < 2 == true`. | 7; `(!a) && b`; the documented grouping; right-associative conditional; 6; true. |
| Q-004-02 | U | Null flow: `null + 1`, `null.a.b`, `null[0]`, `upper(null)`, `null == null`, `null == false`, `null < 1`. | null, null, null, null, true, false, the documented value. |
| Q-004-03 | U | `1/0`, `0/0`, `5 % 0`, `sqrt(-1)`, `1e309`, `-0 == 0`. | Each the documented value (null or an error value); never NaN or infinity shown as text. |
| Q-004-04 | U | `"a" + 1`, `1 + "a"`, `"1" + 1`, `"2" * 3`, `true + 1`. | `a1`, `1a`, `11`, the documented result, the documented result. |
| Q-004-05 | U | `[1,2] == [1,2]`, `{a:1} == {a:1}`, `date(2026,1,1) == date("2026-01-01")`. | Structural equality as documented. |
| Q-004-06 | U | Lambdas: `map([1,2], x => x * 2)`, `map(rows, r => map(r.items, i => i.n + r.base))`, `(a, b) => a + b` as an argument, a lambda as a value (`[x => x]`). | `[2,4]`; captures outer parameter; works; rejected with `expr-syntax`. |
| Q-004-07 | U | 49 nested parentheses; 49 nested lists. | An error value or parse error, not a stack overflow. |
| Q-004-08 | U | Incomplete inputs: `a +`, `f(`, `"abc`, `a ?`, `[1,`. | Parse error flagged `incomplete`. |
| Q-004-09 | U | Complete but wrong: `a +* b`, `f(,)`, `1 2`. | Parse error not flagged `incomplete`, with a position. |
| Q-004-10 | U | Names: unknown name `foo`, unknown function `foo()`, a loop variable shadowing `local`. | `unknown-name`, `unknown-function` from the validator; shadowing as documented. |
| Q-004-11 | U | Every function in `FUNCTIONS` with: no arguments, one too many, null for each argument, a wrong type for each. | No panic; null or an error value; arity errors reported by the validator. |
| Q-004-12 | U | Text in characters: `len("é")` composed and decomposed, `len` of a family emoji, `slice("héllo", 1, 3)`, `indexOf("aé", "é")`. | Counts by the documented unit; never cuts inside a code point. |
| Q-004-13 | U | `deps` of `shared.a.b + local.c[shared.i].d + map(xs, x => x.y)`. | `shared.a.b`, `local.c`, `shared.i`, the path of `xs`; not `x.y`. |
| Q-004-14 | U | `deps` of `today()`, `formatTime(now())`. | Includes `$clock`. |
| Q-004-15 | U | Action list `set(local.a, 1); toggle(local.b)` through `parse_seq`; a trailing `;`; an empty list. | Two calls; accepted or a clear error; empty list is no actions. |

## V-005 Limits

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-005-01 | U | A view with 2,001 nodes. | 2,000 nodes kept; `limit-nodes` once; the cut is at a node boundary. |
| Q-005-02 | U | Depth 33. | Cut with `limit-depth`. |
| Q-005-03 | U | Source of 256 KB plus one byte. | Cut with `limit-source`; the tree is of the first 256 KB. |
| Q-005-04 | U | One text of 16 KB plus one character, ending in a multi-byte character. | Cut on a character boundary with `limit-text`. |
| Q-005-05 | U | `For each={range(501)}`. | An error value or 500 items with a diagnostic, as specified; no partial frame. |
| Q-005-06 | U | `sum(map(range(500), x => sum(map(range(500), y => x * y))))`. | Step limit error value; evaluation stops within the limit. |
| Q-005-07 | U | `repeat("x", 1e9)`, `padStart("a", 1e9)`, `join(map(range(500), x => repeat("y", 100)), "")`. | Size error before allocation. |
| Q-005-08 | UI | A fake `FrameClock` that passes 8 ms after 100 nodes. | The rest of the frame is skipped, the notice shows, `truncated()` is true, the next frame with a fast clock is whole. |
| Q-005-09 | U | Stream past the node limit, then an edit removes half the nodes. | The cut content appears; the diagnostic goes. |
| Q-005-10 | U | 17 `Timer`s; 17 pending requests; 4 `notify` in one list; a 241-character notice. | 16, 16, 3 and 240 with one diagnostic each. |
| Q-005-11 | U | `Timer every={0.1} onTick={append(local.log, now())}` run for 10,000 ticks of fixture time. | The list stops at 500 with a diagnostic; memory bounded. Records the missing state size limit. |

## V-006 State and the reactive cache

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-006-01 | U | `CALC`: write `shared.seats`. | `Runtime::evals` rises by exactly the number of bindings that read `shared.seats`. |
| Q-006-02 | U | Write `shared.a.b`; bindings read `shared.a`, `shared.a.b`, `shared.a.c`, `shared.ab`. | The first two recompute; the last two do not. |
| Q-006-03 | U | `For each={shared.items}` with `bind={item.done}`; toggle row 3. | `shared.items.3.done` written; only row 3's bindings and aggregates over the list recompute. |
| Q-006-04 | U | `For each={filter(shared.items, i => !i.done)}` with `bind={item.done}`. | `bad-bind` from the validator; at run time no write to the wrong row. |
| Q-006-05 | U | Starting `local={{ n: 1 }}`; set `n` to 5; edit the document to `local={{ n: 1, m: 2 }}`. | `n` is 5, `m` is 2. |
| Q-006-06 | U | Same, then edit to `local={{ n: "one" }}`. | The documented rule (keep 5, or reset); assert it and the diagnostic. |
| Q-006-07 | U | `set(local.a.b.c, 1)` where `a` is absent, null, a number, a list. | Creates records for absent and null; refuses or replaces for the others as documented; never panics. |
| Q-006-08 | U | `set(shared.list[10], 1)` on a list of 3. | Documented (refused, or padded with null up to the list limit). |
| Q-006-09 | U | Two runtimes on one `MemoryStore`; one writes `shared.n`; the other calls `sync`. | The second sees the value and recomputes only readers of `shared.n`. |
| Q-006-10 | U | `data.sales` on `DenyAll`. | null; one `host-denied`; the host is asked once across frames. |
| Q-006-11 | U | `set(data.x, 1)`, `set(request.x, 1)`, `bind={data.x}`. | `bad-action` or `bad-bind`; nothing written. |
| Q-006-12 | UI | Two sliders bound to one path; drag one. | The other follows in the same frame. |

## V-007 Patches

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-007-01 | P | Random edits (insert, delete, move, change a prop, change text) on corpus views. | `apply(old, diff(old, new)) == new`. |
| Q-007-02 | U | Remove a subtree of 10 nodes. | One `remove` for its top. |
| Q-007-03 | U | Reverse five keyed children. | Four moves or fewer; children on the longest increasing subsequence do not move. |
| Q-007-04 | U | Order of a diff with removes, inserts and changes. | Removes first, then new document order. |
| Q-007-05 | U | Serialize a `Doc` and a patch list to JSON and back. | Equal. |
| Q-007-06 | U | Apply a patch list twice; apply to the wrong document. | An error, never a panic or a silently wrong map. |
| Q-007-07 | U | An append that only grows a text. | One `set_text` and `set_meta`; no insert. |
