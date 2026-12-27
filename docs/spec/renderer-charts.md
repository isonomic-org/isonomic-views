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

## Keyboard and assistive technology

A canvas chart (bars, lines, areas, scatter, heat map) is one Tab stop with a focus ring. Left
and Right (or Up and Down) step from record to record, Home and End go to the first and the
last, Escape lets go; the box of values shows at the point, and the plot's accessible name is
the point in words ("Feb: web 7, store no value"). Every chart is a figure named by its `label`
(else its kind) whose description sums it up (kind, records, series, each series' lowest and
highest value); under it is a table drawn as nothing, a row per record read as its label and
values, for assistive technology.

## Kinds

`horizontal` draws a bar chart's bars across from the left with the records down the side;
`xTitle` and `yTitle` title the category and value axes (the one down the side above it, the
other under it). A radar chart is the library's: a spoke per record and an outline per series;
two records make two facing spokes. A radial chart draws a ring per record of its first series,
as far round (up to three quarters) as its value is of the largest, with the label and value
at its start. A heat map is a matrix: a row per record, a column per series, each cell in a step
of a five-step sequential palette of the series color over the background, with the lowest
and highest value under it as a scale; a gap is no cell. A funnel draws its first series as
centred bars, each with its value and its share of the first. Bars grow from zero, lines,
areas and dots are revealed from the left, heat map cells fade in, from the theme's plot
motion; radial and funnel charts fade in with the enter motion; reduced motion draws all at
once.

## Records at their edges

In a bar, line, area, heat map or sparkline chart, a record whose values are all null or
missing is a gap in its place: no bar, a break in a line or an area (a lone value between gaps
is a dot), no cell. Any other record no series has a number for (for a scatter chart, also one
whose `x` is no number) is left out; a pie keeps its first series and past twelve slices folds
the rest into one "Other"; a pie, radar, radial or funnel chart draws a value below zero as
nothing. What was left out, and a series field no record has, is one `bad-value` warning on the
chart. A chart with no number at all, or a pie whose slices add up to nothing, draws its box
with "No data". A chart reads up to 20,000 records. Past 500, a bar, line, area or heat map
chart keeps the records that keep its shape (largest-triangle-three-buckets over each record's
total, the first and last always, and a gap's record beside its run), and past 2,000 a
scatter chart keeps one dot per cell of a grid; the chart then says "N points of M". Labels
along an axis are thinned so none runs into the next.
