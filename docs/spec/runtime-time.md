# Time and timers (views-runtime)

Part of the runtime spec ([runtime.md](runtime.md)).

The runtime has no clock. `Runtime::tick()`, called by the renderer at the start of a frame,
asks `Host::time()` for a `Time::new(seconds, offset_minutes)` (seconds since 1970 in UTC; the
reader's offset from UTC in minutes) or nothing. Formulas read it through the scope name `$clock`:
`today()` is the reader's date, `now()` the seconds, and both are null without a clock.
Every formula of a frame sees the time of its tick, and bindings that use `today()`, `now()`,
`formatTime()`, `formatDateTime()` or `relativeTime()` are computed again when it moves. The
name of the reader's zone comes from the host's context (`HostContext::time_zone`, see
[locale.md](locale.md)); the offset is always the clock's, so a zone that changes while the
view is open, or a change of summer time, is seen in the next frame. A host may give a clock only after the
first frame or take it away: the formulas become null and timers stop without one, and start
afresh once it is there. A time that moves backwards, also from the last time known before
the clock went away, is shown as it is, but running timers and request timeouts keep the
wait they had left. A request's timeout counts from the time of the frame it started in,
or from the next frame with a time when that one had none.

A `Timer` runs while the renderer names it in each frame (`Runtime::timer(id, frame)`), so one
in a hidden branch stops and starts afresh when shown again. The tick runs a due timer only if
the way down to it still shows with this frame's state: one hidden between two frames, by its
`If` or `Else` or by its row leaving a `For` or a `Table`, does not run in the next and stops; a
row whose item changed runs with the item as it is now. Timers due in one frame run in document
order, the rows of a `For` in the order of its list and those of a `Table` in the order of
`rows`, and one hidden by a timer that ran before it in that frame does not run. In a part only
the renderer hides (a closed `Dialog`, a `Table` row on another page) the timer is checked as it
was last named. It first fires `every` seconds after it was first named, then every `every`
seconds counted from the frame in which it fired; one that is several periods late fires once.
`repeat` false fires a single time; `running` false stops it. Written as text, `every="2"` is
the period and `repeat="false"` and `running="false"` are false. A pause written between frames
holds before that frame's run, and a one-shot timer that has run keeps no place under the limit;
a timer that then gets a place loses its `limit` warning. `event` in `onTick` counts the runs
from 1. A new `every` seen while the timer runs starts a fresh period from that frame and keeps
the count (writing the same value again keeps the phase; a one-shot timer that has run stays
spent); an `every` that is no longer a positive number stops the timer in that frame, and a
later valid one starts it afresh. A resume after `running` false starts a fresh period from the
frame of the resume and counts from 1 again. The period is at least `Limits::min_timer_ms`
(100 ms, never less), at most `Limits::max_timers` (16) run at once (more leave a `limit`
diagnostic), and without a clock none runs. `onTick` stands as `onLoad` does: no `call` and no `open` without a `confirm`.
`Runtime::next_tick()` is the wait until the next timer.
