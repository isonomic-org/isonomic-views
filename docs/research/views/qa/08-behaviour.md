# QA plan: behaviour (V-076 to V-090)

Conventions: [README.md](README.md). Fixtures: `TODO` is `corpus/todo-list.view`, `CNT` is
`corpus/shared-counter.view`, `FT` is `corpus/focus-timer.view`.

## V-076 `onClick`, `onChange`

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-076-01 | UI | `CNT`: press the button. | The count rises by one; one action list run. |
| Q-076-02 | UI | Press, drag off the button, release. Press outside, drag on, release. | No click either way. |
| Q-076-03 | UI | Focus the button; Space; Enter. | One click each. |
| Q-076-04 | UI | Double click. | Two clicks. |
| Q-076-05 | UI | A disabled button; `disabled={local.busy}` set by its own `onClick`. | Nothing; after the first click the second does nothing. |
| Q-076-06 | UI | `onChange` on a slider: order of effects. | The bind is written before `onChange`; `event` equals the new value; one redraw. |
| Q-076-07 | U | `onClick={local.n + 1}`; `onClick="set(local.n, 1)"` (a string). | `bad-action` each. |
| Q-076-08 | UI | A `Link` with `onClick`; with `to`; with both. | Runs the list; asks `Host::open`; the list wins. |
| Q-076-09 | UI | A button inside a `For` row uses `item` and `index`. | Values are the row's at the time of the press. |
| Q-076-10 | UI | Press a button while the view is still streaming below it. | The click is handled; nothing is lost. |

## V-077 Actions

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-077-01 | U | `set(local.a, 1); set(local.b, local.a + 1)`. | `b` is 2 (later actions see earlier writes). |
| Q-077-02 | U | `set(local.n, local.n + 1); set(local.n, local.n + 1)` from 0. | 2. |
| Q-077-03 | U | `toggle` on true, false, null, 0, `"x"`. | false, true, then as documented. |
| Q-077-04 | U | `append` to a list, to null, to a number, to a list of 500. | Appended; a new list (or refused); refused; refused with a limit diagnostic. |
| Q-077-05 | U | `remove(path, 1)`, `remove(path, -1)`, `remove(path, 99)`, `remove(path, x => x.done)`, `remove(path, x => true)`. | Second item gone; documented; no change; all done items gone; empty list. |
| Q-077-06 | U | `reset(local.a)`; `reset()`; `reset(shared.a)`. | Starting value back; all of `local` back, `shared` untouched; starting value back. |
| Q-077-07 | U | `reset()` while a text field bound to `local.t` has the focus. | The field shows the starting value; no stale write on the next keystroke. |
| Q-077-08 | U | `open("doc:pricing")` on a granting fixture host and on `DenyAll`. | `Effect::Host { ok: true }`; `ok: false` with a diagnostic. |
| Q-077-09 | U | `call("save", {v: 1}, local.r)` with `Reply::Now(7)`. | `local.r` is 7; the list goes on. |
| Q-077-10 | U | A list whose second action fails at run time (a path through a number). | Documented: the rest is dropped or runs; one diagnostic. |
| Q-077-11 | U | `set(item.done, true)` inside `For each={shared.items}`; inside `For each={filter(...)}`. | Writes the stored row; `bad-action` for the derived list. |
| Q-077-12 | U | `set(local.big, repeat("x", 20000))`. | Size error; nothing written. |
| Q-077-13 | U | Arguments are evaluated when the action runs, not when the list starts: `query("a", local.x); set(local.y, local.x)` with a late answer that fills `local.x`. | `y` is the answer. |

## V-078 `onLoad`

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-078-01 | U | `onLoad={set(local.n, 1)}`: load; load again; append more source; apply an edit. | Runs once. |
| Q-078-02 | U | Stream `<View version="0.1" onLoad={set(local.n, 1); set(local.m` and stop. | Nothing has run (the opening tag is not whole). |
| Q-078-03 | U | The root without `onLoad`: stream the opening tag, then edit to add `onLoad`. | Does not run (the root counted as loaded). |
| Q-078-04 | U | `onLoad={query("orders", local.rows)}` held, then settled. | `pending` true at once; rows after. |
| Q-078-05 | U | `onLoad={call("x")}`; `onLoad={open("y")}`. | Refused without asking the host; `bad-action` at validation. |
| Q-078-06 | U | `onLoad={confirm("Load sample data?"); call("seed")}`; agree. | The host is asked. |
| Q-078-07 | UI | `onLoad={notify("Welcome")}`. | The toast appears with the first frame. |
| Q-078-08 | U | Two runtimes on one document. | Once each. |

## V-079 Timer

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-079-01 | U | `Timer every={1} onTick={set(local.n, event)}`; move the fixture clock 0.9 s, 1.0 s, 3.0 s, drawing a frame each time. | No tick; first tick with `event` 1; then at 2 and 3. |
| Q-079-02 | U | Move the clock 10 s in one step. | One tick (late timers fire once); the next is `every` after that frame. |
| Q-079-03 | U | `repeat={false}`. | One tick, never again. |
| Q-079-04 | U | `running={local.on}` false, then true. | No ticks while false; the period starts afresh (or resumes: as documented). |
| Q-079-05 | U | The timer inside `If`; hide for 5 s; show. | No ticks while hidden; first tick `every` after it is shown again; `event` restarts at 1. |
| Q-079-06 | U | `every={0.01}`; `every={0}`; `every={-1}`; `every={null}`. | Held to 0.1; `bad-value` for constants; no tick storm. |
| Q-079-07 | U | 17 timers. | 16 run; a `limit` diagnostic. |
| Q-079-08 | U | No clock. | Never ticks; `next_tick()` is none. |
| Q-079-09 | U | `onTick={call("x")}`; `onTick={confirm("?"); call("x")}`. | Refused; allowed after a yes. |
| Q-079-10 | U | `onTick` sets the state that hides its own timer. | Stops; no panic. |
| Q-079-11 | UI | `FT`: start the timer and run 10 minutes of fixture time at 1 s steps. | The display never skips or repeats a second; reaches zero exactly; stops. |
| Q-079-12 | UI | `Runtime::next_tick()` drives the only real wait. | With the fixture clock still, no frames are requested. |
| Q-079-13 | U | A timer in each row of a 20-row `For`. | 16 run, the rest report the limit. |
| Q-079-14 | U | The clock moves backwards 30 s. | No burst; ticks resume `every` after the new time. |

## V-080 `If` and `For`, V-081 `Else`

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-080-01 | U | `If when` with true, false, null, 0, 1, `""`, `"a"`, `[]`, `[0]`, `{}`. | The documented truthiness table, the same as `&&` and `? :`. |
| Q-080-02 | U | `For each` with a list, null, a record, a number, text. | Rows; nothing; documented for the rest; no panic. |
| Q-080-03 | U | `as="t" index="i"`; nested `For` both using `item`. | Names bound; the inner shadows the outer. |
| Q-080-04 | UI | A text field in each row; type in row 2; append a row; remove row 0. | Today: by stored path, the text stays with its item. For a derived list record what happens (gap). |
| Q-080-05 | UI | `If` hides a field with typed text, then shows it. | The bound value is kept; unbound renderer state is gone. |
| Q-080-06 | U | 500 rows; 501 rows. | 500 drawn; the limit as specified. |
| Q-080-07 | UI | `If` and `For` add no wrapper: a `Row` with `If` children. | Children lay out as direct children of the row (gap and alignment apply). |
| Q-080-08 | U | State for instances not rendered is dropped: shrink the list from 10 to 3, grow to 10. | Rows 4 to 10 are fresh. |
| Q-081-01 | U | `If` false then `Else`; `If` true then `Else`. | Else shows; else hidden. |
| Q-081-02 | U | `If a`, `Else when b`, `Else when c`, `Else` over all eight truth combinations. | Exactly one branch shows: the first true one, else the last. |
| Q-081-03 | U | Text, a comment and whitespace between `If` and `Else`. | Chain intact. |
| Q-081-04 | U | A `Divider` between them; `Else` first in its parent; `Else` after `For`; `Else when` after a plain `Else`. | `else-without-if` each; draws nothing. |
| Q-081-05 | U | Stream so the `If` is complete and the `Else` is half-written. | No error for the partial `Else`; when whole, the chain works. |
| Q-081-06 | U | A chain inside `Menu`. | The right items show. |

## V-082 to V-087 (missing or partial): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-082-01 | UI | `onKey={{ "cmd-k": toggle(local.open) }}` on `View`; press the chord with focus on a button, in a text field, with nothing focused. | Wanted: toggles in all three. |
| Q-082-02 | UI | `onKey={{ "a": ... }}` on `View`; type `a` in a text field. | Wanted: the field gets the letter; the handler does not run. |
| Q-082-03 | UI | The same chord on a `Card` and on `View`; focus inside the card. | Wanted: the card's handler only. |
| Q-082-04 | UI | `onBlur={set(local.touched, true)}` on a field; Tab away; click away; the window loses focus. | Wanted: once per leave. |
| Q-082-05 | UI | `hover={local.h}` on a card; move in, across, out. | Wanted: two writes in total. |
| Q-082-06 | U | A hover-started list with `call`. | Wanted: refused (no standing). |
| Q-083-01 | UI | Reorderable `TODO`: drag row 3 above row 1. | Wanted: the list is `[3, 1, 2, ...]`; row state (focus, typed text) follows the items; one `move`. |
| Q-083-02 | UI | Keyboard: Space on the handle, arrow up twice, Space; then again with Escape. | Wanted: moved; cancelled with the list unchanged. |
| Q-083-03 | UI | Drag near the bottom edge of a `ScrollArea`. | Wanted: auto-scroll. |
| Q-084-01 | U | Define and use twice with different props; a field inside each. | Wanted: separate state per use; IDs stable when unrelated source changes. |
| Q-084-02 | U | Use before definition while streaming; recursion; a name that shadows `Button`. | Wanted: placeholder then content; `bad-value`; `bad-value`. |
| Q-085-01 | UI | `go("detail")`, `go("edit")`, `back()`, `back()`, `back()`. | Wanted: detail, edit, detail, list, no change. |
| Q-086-01 | U | `copy("x")` from `onClick`, from `onTick`, on `DenyAll`. | Wanted: host asked; refused without asking; refused with a diagnostic. |
| Q-087-01 | UI | An `If` turns true with motion on, with reduced motion, in headless capture. | Wanted: fades in over the token duration (fixture clock); appears at once; appears at once. |

## V-088 to V-090 Functions

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-088-01 | U | `upper`, `lower`, `trim` on mixed scripts, `ß`, `İ`, leading and trailing tabs and no-break spaces. | Unicode-aware and locale-free; documented for the special cases. |
| Q-088-02 | U | `replace("aaa", "a", "b")`, `replace("abc", "", "x")`, `split("a,b", ",")`, `split("abc", "")`, `split("", ",")`. | `bbb`; unchanged or documented; `[a, b]`; characters or documented; `[""]` or `[]` as documented. |
| Q-088-03 | U | `indexOf("héllo", "l")`, `indexOf([1,2,3], 2)`, `indexOf("a", "")`, not found. | 2; 1; 0; -1. |
| Q-088-04 | U | `padStart(7, 3, "0")`, `padStart("abc", 2)`, `padEnd("a", 4, "xy")`, `padStart("a", 3, "")`. | `007`; `abc`; `axyx`; documented. |
| Q-088-05 | U | `repeat("ab", 3)`, `repeat("a", 0)`, `repeat("a", -1)`, `repeat("a", 1.5)`. | `ababab`; empty; empty or null; documented. |
| Q-088-06 | U | `plural(1, "seat", "seats")`, 0, 2, -1, 1.5, null. | `1 seat`, `0 seats`, `2 seats`, then as documented. |
| Q-088-07 | U | `title("hello WORLD")`, `match("555-1234", "###-####")`. | Wanted: `Hello World`; true. Today: `unknown-function`. |
| Q-089-01 | U | `date("2026-02-30")`, `date("2026-2-3")`, `date(2026, 13, 1)`, `date("x")`. | null each (or documented normalisation). |
| Q-089-02 | U | `addMonths(date(2026,1,31), 1)`, `addMonths(date(2024,2,29), 12)`, `addDays(d, -1)` across a year end. | 28 February; 28 February 2025; 31 December. |
| Q-089-03 | U | `weekday(date(2026,12,7))` (a Monday); `daysBetween(a, b)` with `b` before `a`. | 0; negative. |
| Q-089-04 | U | `formatDate(d)` and each token `yyyy MMMM MMM MM dd d EEEE EEE`; a literal word in the pattern. | English names; unknown letters literal as documented. |
| Q-089-05 | U | `formatTime(t, "h:mm a")` at 00:00, 00:59, 12:00, 12:01, 23:59 with offsets -720 and +840. | `12:00 AM`, `12:59 AM`, `12:00 PM`, `12:01 PM`, `11:59 PM` at the reader's offset. |
| Q-089-06 | U | `duration(0)`, `59`, `60`, `3599`, `3600`, `86400`, `-5`, `1.9`. | `0:00`, `0:59`, `1:00`, `59:59`, `1:00:00`, `24:00:00`, documented, documented. |
| Q-089-07 | U | `number(1234.5)`, `number(-0.004, 2)`, `currency(1234)`, `currency(-5, "EUR")`, `percent(0.256, 1)`, `compact(999)`, `compact(1000)`, `compact(1500000)`, each with null. | `1,234.5`; `0.00` or `-0.00` as documented; `$1,234.00`; documented; `25.6%`; `999`; `1K`; `1.5M`; null. |
| Q-090-01 | U | With a host locale of German: `number(1234.5)`, `formatDate`, `currency(5, "EUR")`. | Wanted: `1.234,5`; German month names; `5,00 €`. Today: English. |
| Q-090-02 | U | `relative(now() - 90)`, at 59 s, 60 s, 3,599 s, 86,400 s, in the future. | Wanted: the threshold table; recomputes only when the wording changes. |

## Decisions needed

- Q-077-03 to Q-077-05, Q-077-10; Q-079-04; Q-080-01, Q-080-02; Q-088-02, Q-088-04 to
  Q-088-06; Q-089-01, Q-089-06, Q-089-07.
