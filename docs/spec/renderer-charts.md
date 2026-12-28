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
the point in words ("Feb: web 7, store no value"); a scatter chart walks its dots from the
lowest `x` to the highest. Every chart is a figure named by its `label` (else its kind) whose
description sums up every record it read, before any are thinned (kind, records and how many
are shown, series, each series' lowest and highest value); under it is a table drawn as
nothing, a row per record drawn read as its label and values, for assistive technology. When
not every record is drawn the table's name says how many of all it holds ("data, 500 of 20000
records") and a last row says how many are not drawn.

Axis ticks, the box of values, a pie's and a funnel's labels, the summary and the table write
their numbers and dates in the locale of the pane that drew the chart ([locale](locale.md)),
even when another pane, read in another language, draws after it; "No data" and the line when
every series is hidden are the words `chart.empty` and `chart.hidden`.

## Kinds

`horizontal` draws a bar chart's bars across from the left with the records down the side;
`xTitle` and `yTitle` title the category and value axes (the one down the side above it, the
other under it); a heat map's values are its colors, so its `yTitle` stands before its scale. A radar chart is the library's: a spoke per record and an outline per series;
two records make two facing spokes. A radial chart draws a ring per record of its first series,
as far round (up to three quarters) as its value is of the largest, with the label and value
at its start; a null (or a ring hidden in the legend) is its track alone, read as "no value". A heat map is a matrix: a row per record, a column per series, each cell in a step
of a five-step sequential palette of the series color over the background, with the lowest
and highest value under it as a scale; a gap is no cell. A funnel draws its first series as
centred bars, each with its value and its share of the first stage's; a null is no bar, read
as "no value", and with no first value no stage shows a share. Bars grow from zero, lines,
areas and dots are revealed from the left, heat map cells fade in, from the theme's plot
motion; radial and funnel charts fade in with the enter motion; reduced motion draws all at
once.

## Records at their edges

In a bar, line, area, heat map, sparkline, radial or funnel chart, a record whose values are
all null or missing is a gap in its place: no bar, a break in a line or an area (a lone value
between gaps is a dot; a sparkline breaks the same way), no cell, a ring's track alone, a
funnel stage with no bar; it reads as "no value". A pie, radial or funnel chart reads only
its first series, before any record is left out. Any other record no series has a number for (for a scatter chart, also one
whose `x` is no number) is left out; a pie keeps its first series and past twelve slices folds
the rest into one "Other"; a pie, radar, radial or funnel chart draws a value below zero as
nothing. What was left out, and a series field no record has, is one `bad-value` warning on the
chart. A chart with no number at all, or a pie whose slices add up to nothing, draws its box
with "No data". A chart reads up to the host's `Limits::max_chart_records` records (20,000 by
default); the records past it are counted in the "N points of M" the chart reports and named
in its `bad-value` warning ("50 records past the first 100 not read"). Past 500, a line, area
or sparkline chart is downsampled to the records that keep each series' shape: the first and
the last, each series' lowest and highest value, the first null in each bucket, a null wherever
one lies between two values kept (so no gap is bridged), and per bucket the record of largest-triangle-three-buckets over the series' values,
each series with an even share of the 500 (at least 50); a stacked chart thins by each
record's total, the shape it draws on top. Past 2,000 dots, a scatter chart keeps one record
per cell of a grid sized so that all its series draw no more than 2,000 dots. Categories are
never sampled: past 500 bars or heat map rows, 24 radar spokes or radial rings, or 50 funnel
stages, a chart draws its first records and says under it "Showing the first N of M." (or
"Showing N of M." when some records before them were left out); a pie past twelve slices says
"The last K slices are folded into "Other"." The chart then reports "N points of M", M counting
every record given, left out, folded or not read. A chart is "No data" only when no record
read has a number, not when only the first records drawn are gaps. Labels along an axis are thinned so none runs into the next.
