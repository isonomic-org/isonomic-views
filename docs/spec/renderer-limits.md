# Renderer: limits of a frame and of the window

Part of the [renderer](renderer.md) spec.

## Budget

The pane counts the elements it builds and checks a `FrameClock` before each node. Past
`Limits::max_render_elements` elements or `Limits::max_render_us` the rest of the frame is
skipped, a notice is shown, and `truncated()` is true; a dialog or popover starts its own
count and clock. The count cuts a view at the same place on every machine, and a list as long
as the list limit fits it; the clock is a guard against a frame that would hold the app up.
Tests inject a fake clock. A `For` over a list longer than `max_list` draws its first
`max_list` items and under them a muted line, "Showing the first 500 of 10,000.", which is
also what `shown` gives for the `For`. A `Stat` whose value failed to evaluate (a broken
expression or one out of steps) shows its dash and under it "Could not be worked out" in the
`danger` tone; a value that is merely null shows only the dash.

## Presses

A button takes one click of the reader per frame: a second click on the same instance before
the view has drawn again is dropped, since the first may have removed or changed the row the
reader saw. Clicks with a frame between them, as in a double click, each count. A press from
the host (`ViewPane::press`) always runs.

## Notifications in a narrow window

A notification is never wider than the window between the notification margins: in a narrow
window, and when the window narrows while one is up, it takes that width
(`style::fit_notifications`), and a wide window gives it the theme's width again. The
component library keeps one notification width for the whole app, so with several windows it
is the narrowest one's, until that window widens or closes. A width the theme is given later
is the one a wide window gets back.
