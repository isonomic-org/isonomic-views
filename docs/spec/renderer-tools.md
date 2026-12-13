# Renderer: headless rendering and the playground

Part of the [renderer](renderer.md) spec.

## Headless rendering

With the `headless` feature, `headless::render` opens a hidden window, draws, captures a
screenshot and crops it to its content. `views-shots` renders files to PNG in light and dark;
`views-report` prints timings (parse, evaluate, build, layout and paint, and the frame rate
over 30 frames while every card's state changes, for a view of about 500 nodes and one at the
2,000-node limit, each against one frame at 60 Hz), and exits non-zero when a view has an error, draws nothing or
streams in to a different view than the one parsed at once; the timing targets only inform.
Besides parse, evaluate, build and `Artifact::append`, it times the path a host runs
(`headless::host_path`): the view streamed into a pane in a window 24 bytes at a time with a
frame after each `ViewPane::append` (in all, and the worst chunk), and 30 values of a drag of
the slider every card follows, each a frame (in all, and the worst frame), against one frame
at 60 Hz.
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

Shots are made to be compared: the sample host's clock is `fixtures::SAMPLE_TIME`, the width is
720, and `views-shots` stops, naming them, when a font family the theme draws with is missing
(`headless::missing_fonts`) rather than fall back on another font. `baseline::compare` compares a
shot with an approved one under a `Tolerance`: a channel may move by `per_pixel`, and with
`skip_edges` a pixel whose new colour lies within the colours of the eight around it in the other
shot, on an edge, is anti-aliasing and not a change; more than `max_pixels` changed, or another
size, is a change. `STRICT` counts every pixel; `SAME_SETUP` (8 levels, edges skipped, none
allowed) is for baselines made on the same renderer and fonts.

## Playground

`cargo run -p views-playground`: source on the left (edits re-render live), the view on the right,
diagnostics with line and column below, example views from the corpus, and "Replay as a stream",
which feeds the current source in six characters every 16 ms. The playground grants sample data
(`fixtures::host`, test support outside the stable API) so data-bound views show content, and sets
that host's clock from its own every 250 ms, in UTC (offset 0). Its clock is a `Clock`: the system's
(`Playground::new`), or `Clock::manual` for a test, which starts no timers and moves only when
`Playground::advance` lets time pass (the replay then feeds one chunk per whole 16 ms).

Typing in the editor while a replay runs ends the replay, and the view is drawn from what the
editor holds, typing included. A change of appearance while the window is open is drawn in the
next frame, and a source at the size limit draws (one byte over says `limit-source` and draws
what came before).

`views-playground --help` lists its arguments, which come in any order: `--file <path>` opens
the view in a file (one that cannot be read is an error before a window opens), `--replay`
streams it in at once, `--speed <n>` feeds `n` characters per tick, `--stop-at <byte>` ends the
stream at that byte (moved back to the start of a character), and `--press <x,y>` presses the
window at that point, as a left press and release given to the window, on the first frame
after the stream is in. An unknown argument or a value that does not read prints the usage and
exits non-zero. So a view at a given point of a stream is one command:
`cargo run -p views-playground -- --file corpus/todo-list.view --replay --stop-at 400`.
