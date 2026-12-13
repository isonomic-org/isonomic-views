# Renderer: charts

Part of the [renderer](renderer.md) spec. The props are in the catalog (`Chart`); this page
says what a reader does with a chart and how a chart draws its records at their edges.

## Pointer and legend

On the canvas, the pointer over the plot draws a crosshair at the record under it, a dot on
each series there and a box with the record's label and each series' value; over a scatter
chart it shows the `x`, `y` and `size` of the dot within reach. A scatter chart's optional
`size` field scales each dot's area between a small and a large dot. Each legend entry is a
toggle: a press hides its series (a pie's slice), dims the entry and draws its swatch as an
outline, and the axis fits what is left; a second press shows it. The hidden entries are the
renderer's, per chart instance, by their place in the legend; with every one hidden the chart
says how to show them.

## Records at their edges

A record no series has a number for (for a scatter chart, also one whose `x` is no number) is
left out; a pie keeps its first series, draws a slice below zero as nothing, and past twelve
slices folds the rest into one "Other". What was left out, and a series field no record has, is
one `bad-value` warning on the chart. A chart with no record left, or a pie whose slices add up
to nothing, draws its box with "No data". Past twelve records, a chart of one series labels six
of them along x, spread from the first to the last.
