# Catalog: sheets, split panes, carousels, galleries and toggles

Part of the [catalog](catalog.md) spec. The renderer side is in
[renderer-overlays.md](renderer-overlays.md).

## Sheet

`Sheet` is a panel that slides in from an edge of the pane over a dimmed backdrop. `bind` (a
true/false state path, required) opens and closes it. `side` is `end` (the default), `start`,
`top` or `bottom`; `size` (sm, md, lg) is its width from the side or its height from the top or
bottom. `title` and `description` head it. `dismissible` (default true) lets Escape, a press on
the backdrop and the close button shut it; closing writes false to `bind` and runs `onClose`.
Like a `Dialog` it holds the focus while open and gives it back where it was. A `Sheet` inside a
`Dialog`, `Popover` or another `Sheet` is `misplaced`, and so is a `Dialog` inside a `Sheet`. A
`Sheet` ends the form around it, as a `Dialog` does.

## Split and SplitPane

`Split` lays two or three `SplitPane` children side by side (`direction="row"`, the default) or
one above another (`column`), with a handle between each pair. `SplitPane` takes `label` (it
names the region), `size` (a starting share in percent), `min` (xs, sm, md, lg; the smallest the
pane may get) and `collapsed` (a hidden pane gives its room to the others). Shares without a
`size` split what is left evenly. `bind` holds the shares as a list of percents: dragging a
handle or moving it with the keys writes the rounded list there and runs `onChange` with it.
`height` sets the height of a column split. A `Split` with more than `MAX_PANES` (3) panes is
`invalid-child` for each extra pane; one with fewer than two is a warning.

Each handle is a splitter for assistive technology, with its value, minimum and maximum in
percent. With the focus on it, the arrow keys along the split move it by 2 percent (10 with
Shift), Home and End move it to either limit.

## Carousel

`Carousel` shows its children as slides, `per` (1 to 4) at a time, with Previous and Next
buttons and a dot for each position (`dots="false"` hides them). `label` (required) names it.
`loop` wraps from the last slide to the first. `bind` (a number path) holds the index of the
first slide shown; moving writes it and runs `onChange` with it. A `For` inside makes one slide
per item.

## Gallery

`Gallery` lays out pictures from `items`, a list of records with `asset`, `alt` and an
optional `caption`, in a grid of `columns` (1 to 6) at a `ratio`. `max` (default 24) is the most
tiles shown; the last one counts the rest. `label` names it. A press on a tile opens it in a
viewer over the pane: the picture with its caption, "n of m", and Previous, Next and Close
buttons; the arrow keys step and Escape closes. `bind` (a number or null) holds the index open
in the viewer, so actions can open and close it. A picture the host does not allow shows its
`alt` in the tile.

## Toggle and ToggleGroup

`Toggle` is a button that stays pressed. `bind` is a true/false path; `label`, `icon` and
`iconOnly` (the label becomes its accessible name and tooltip) set its face. `variant` (ghost,
outline), `size` and `disabled` work as on `Button`; `onChange` runs with the new value. A
`Toggle` with neither label nor icon is `missing-prop`, and an icon-only one without a label (or with a
blank one) gets the `icon-button-without-label` warning, as a `Button` does.

`ToggleGroup` is a row of such buttons from `options`, as `SegmentedControl` takes them. One is
pressed at a time; `multiple` lets several be pressed, and `bind` then holds a list. `required`
keeps the last one pressed. `label` names the group.
