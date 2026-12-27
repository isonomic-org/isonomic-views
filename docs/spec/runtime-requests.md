# Requests to the host (views-runtime)

Part of the runtime spec ([runtime.md](runtime.md)), under its Actions.

`query` and `call` go to `Host::query_begin` and `Host::call_begin` with a `Request { ticket,
name, args }`. `Reply::Now(value)` stores the value and the list goes on. `Reply::Later` gives
`Effect::Waiting { request, ticket }` and holds the rest of the list, with its loop variables
and `event`, until `Runtime::settle(ticket, answer)`: a value is stored and the rest runs; a
failure records a diagnostic and drops the rest. A failure at once also stops the list, and an
answer at once that cannot be stored (over a limit on the size of state) is such a failure:
nothing is stored, `request.NAME.error` says why, and the effect is `Effect::Host { ok: false }`
with the message, as for a later answer that cannot be stored. A
newer request of the same kind and name replaces one still waiting (its answer is then
ignored), and at most `Limits::max_waiting` (16) wait at once: one more that the host answers
`Reply::Later` fails at once ("too many requests are waiting for an answer") and the host hears
its ticket through `Host::cancel`. `Runtime::waiting()` lists them.
A request also stops waiting, its rest dropped and a late answer ignored, when a list runs
`cancel(name)` (every query and call of that name; nothing waiting is no error, and the
requests it ends read as neither pending nor failed, unless a newer request of the name has
ended since), when the node whose list started it leaves the document,
or when `Runtime::set_request_timeout(Some(seconds))` is set and that much host time has passed
since it started (checked by `tick`; `request.NAME.error` says it timed out; a request that
began while the host gave no time counts from the first tick that has one). Each is told to
the host through `Host::cancel(ticket)`, and `cancel` and a timeout give
`Effect::Cancelled { requests }`. A request started from a row of a `For` belongs to the node
in the template, not to the row: taking the row out of the list leaves the request waiting,
and its answer runs the rest in that row's frame.

A node's `onSuccess` and `onError` actions (on a `Button` or a `Form`) run when the last
`query` or `call` of its press (`onClick`) or submit (`onSubmit`) ends: `onSuccess` once that request succeeded and the
rest of the list has run (after `settle` when the answer came later), `onError` when it
failed, at once, later or by a timeout, with the message as `event`. A list with no request
runs neither, nor does one that stops for a `confirm`, one whose request was cancelled, or
a request from another list (`onHover`, the hooks themselves). While a request that a node's
press or submit started waits, the node is busy
(`Runtime::busy(id, frame)`): a busy `Button` shows its spinner and takes no press.

The read-only `request` scope holds, for the latest request of each name, `pending` (true or
false) and `error` (the message, or null): `request.orders.pending`. A name never requested
reads as null. A `query` and a `call` of one name share its entry, which follows the newest
request of that name by its ticket: the end of an older one (an answer, a failure, a timeout,
its node leaving) changes nothing while a newer one has started, so `request.save.pending`
stays true while a newer `call("save")` waits after an older `query("save", ...)` was
answered. When a request starts or ends, only the bindings that read that name
(`request.orders...`, `request["orders"]`) or the whole scope (`keys(request)`) are computed
again, and only when its `pending` or `error` changed.

## The reader's act

`Request::act` is the reader's act that made the request (`Act { serial, prop }`), or `None`.
Every `Runtime::dispatch` and every `Runtime::answer` is a new act with a new serial; all the
requests one act makes share it, and `prop` is the event prop of the list. A hover, the view's
own lists (on load, from a timer) and what runs after a late answer (`Runtime::settle`) carry
none. A host uses it to forward only what the reader did, once per act (see
[catalog-tiers.md](catalog-tiers.md)). `Request::new(..).by(Act::new(serial, prop))` makes one
for a host's own tests.

## Open targets

`open(target)` hands the host the target's text exactly as evaluated: no trimming, no filtering
(a number `3` arrives as `3`). The runtime never opens anything itself; the host is the judge.
With the text it reads the target's kind, `target_kind` (`OpenTarget { kind, text }`), so a
host can grant records and refuse addresses without a parser of its own:

| Kind | Written form | Example |
|---|---|---|
| `Document` | `doc:<id>` | `doc:plan` |
| `Record` | `<source>:<id>`: a source name (a letter, then letters, digits, `_`, `-`) and an id (letters, digits, `_`, `-`, `.`) | `orders:42` |
| `Address` | an `http` or `https` URL with a host, or `mailto:` with an `@` | `https://example.test/a?b=1` |
| `Other` | anything else, also a target with spaces or control characters, or a source that is a URL scheme (`javascript:x`, `file:///x`, `data:...`) | `javascript:x` |

The runtime calls `Host::open_target(&OpenTarget)`, which by default hands the text to
`Host::open`; a host should refuse `Other`. A refusal is an `action` warning and the list goes
on; a followed `Link` goes the same way. The validator warns (`bad-value`) on a literal target
of kind `Other`.

## Rate caps

Rate caps hold per view over host time, whether a press or a timer started the action: in any
`Limits::rate_window_ms` (10 s) a view shows at most `max_notices_per_window` (6)
notifications, puts at most `max_questions_per_window` (3) questions and starts at most
`max_requests_per_window` (20) host requests (`query`, `call`, `open`). One more is skipped
before it reaches the host or the screen, as a failed action: a skipped `notify` or `confirm`
lets the list go on, a skipped `query` or `call` stops it, and the place gets one `limit-rate`
warning. The window is half-open, so one more goes through exactly one window after the first;
host time that goes back clears it. Without host time only the per-list cap holds. A `confirm`
refused because a question is already open is not counted.
