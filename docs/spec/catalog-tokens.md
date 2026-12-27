# Catalog tokens

Part of the [catalog spec](catalog.md).

Tones (`neutral info success warning danger accent`), a named palette, spacing steps
(0 1 2 3 4 5 6 8 10 12 × 4 px), size steps for width and height, height words
(`xs sm md lg xl`), and the icon list. The class subset covers layout, spacing and whether
text can be selected (`select-none`, `select-text`) or is cut after some lines
(`line-clamp-N`, 1 to 6), plus `min-h-N` and `max-h-N` (size steps), `aspect-W/H` (the
ratios `Image ratio` takes), `row-span-N` and `place-*` (where a child of a `Stack` sits:
`top-start` to `bottom-end`, or `center`). Any class may carry a breakpoint prefix, `sm:`,
`md:` or `lg:` (`BREAKPOINTS`: 480, 720 and 1024 px); it holds when the pane is at least
that wide and wins over the bare class. `Grid cols` also takes a record by breakpoint
(`{ base: 1, md: 2 }`, read with `at_width`), `Grid min` a size step and `Grid tracks`
one to six shares from `1fr` to `6fr` (a `bad-value` otherwise); a constant `Grid cols`
outside 1 to 6, or a fraction, is a `bad-value` warning. A `Sticky` must be the
first child of a `ScrollArea` (`invalid-child`). Anything else, including bracketed
arbitrary values, other prefixes and numbers written with a sign or a leading zero
(`gap-+3`, `p-03`), is a `bad-class` error.

Icons: `icons()` is the component library's icon set (2,380 names, kept one per line in
`src/icons/*.txt`), without brand and product marks and without icons whose drawing does not
match their name. `is_icon` checks a name. The authoring guide lists `COMMON_ICONS` (151 names)
and says the rest are accepted; a wrong name is an error whose hint carries up to four near
names from `suggest_icons` (the closest spelling, then names sharing a word, so `trash-2` finds
`trash-can`). The JSON Schema holds the list once, as `$defs/icon`.
