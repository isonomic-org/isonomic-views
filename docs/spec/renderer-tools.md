# Renderer: headless rendering and the playground

Part of the [renderer](renderer.md) spec.

## Headless rendering

With the `headless` feature, `headless::render` opens a hidden window, draws, captures a
screenshot and crops it to its content. `views-shots` renders files to PNG in light and dark;
`views-report` prints timings, and exits non-zero when a view has an error, draws nothing or
streams in to a different view than the one parsed at once; the timing targets only inform.
`cargo xtask report` builds it for release, or under CI (`CI` set, and not `0` or `false`)
reuses the screenshots' debug build, and the required checks run it. The digests of the
generated guide files (`docs/generated.sha256`) are compared by a test of the xtask crate,
which the required checks run with the other tests. On Linux this needs a Vulkan driver; Mesa's
software driver is enough.

A corpus view may have a `<name>.drag` file: `x0 y0 x1 y1`, a pointer drag made before the
shot (a press when both points are the same), and optionally a fifth number, the height of the
window, for a shot that is not cropped (a dialog dims the whole window). Every shot is taken
with reduced motion, so it shows end states only: what a press opened is fully there, and a
value that changed after the first frame, an opening section or a spinner is never caught half
way.

## Playground

`cargo run -p views-playground`: source on the left (edits re-render live), the view on the right,
diagnostics with line and column below, example views from the corpus, and "Replay as a stream",
which feeds the current source in six characters every 16 ms. The playground grants sample data
(`fixtures::host`, test support outside the stable API) so data-bound views show content, and sets
that host's clock from its own every 250 ms, in UTC (offset 0). Its clock is a `Clock`: the system's
(`Playground::new`), or `Clock::manual` for a test, which starts no timers and moves only when
`Playground::advance` lets time pass (the replay then feeds one chunk per whole 16 ms).
