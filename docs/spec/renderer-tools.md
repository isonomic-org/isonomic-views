# Renderer: headless rendering and the playground

Part of the [renderer](renderer.md) spec.

## Headless rendering

With the `headless` feature, `headless::render` opens a hidden window, draws, captures a
screenshot and crops it to its content. `views-shots` renders files to PNG in light and dark;
`views-report` prints timings (parse, evaluate, build, layout and paint, and the frame rate
over 30 frames while every card's state changes, for a view of about 500 nodes and one at the
2,000-node limit, each against one frame at 60 Hz), and exits non-zero when a view has an error, draws nothing or
streams in to a different view than the one parsed at once; the timing targets only inform.
`cargo xtask report` builds it for release, or under CI (`CI` set, and not `0` or `false`)
reuses the screenshots' debug build, and the required checks run it. The digests of the
generated guide files (`docs/generated.sha256`) are compared by a test of the xtask crate,
which the required checks run with the other tests. On Linux this needs a Vulkan driver; Mesa's
software driver is enough.

A corpus view may have a `<name>.drag` file: `x0 y0 x1 y1`, a pointer drag made before the
shot (a press when both points are the same), and optionally a fifth number, the height of the
window, for a shot that is not cropped (a dialog dims the whole window). Such a shot is taken
with reduced motion, so what the press opened is fully there.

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
