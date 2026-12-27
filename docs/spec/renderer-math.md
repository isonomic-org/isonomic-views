# Renderer: math

Part of the [renderer](renderer.md) spec. The props are in the catalog (`Math`); this page
says which notation is read and how a formula draws.

`Math` reads `tex`, a subset of TeX notation, in pure Rust with no network
(`views_runtime::math`), lays it out in em units, and paints glyphs, rules and strokes in the
theme's text color. `display` sets the formula on its own line, centred and larger, with limits
above and below big operators; otherwise it sits in the text, and a formula wider than its room
scrolls sideways.

## What is read

- Letters (in italic), digits, operators and punctuation, with spacing by class: ordinary,
  binary operator, relation, opening, closing and punctuation.
- Superscripts and subscripts (`x^2`, `a_{ij}`, both at once) and primes (`f'`).
- `\frac`, `\sqrt` and `\sqrt[n]`, `\left( … \right)` fences that grow with their body.
- Greek letters, common operators and relations (`\pm`, `\times`, `\leq`, `\neq`, `\approx`,
  `\in`, …), arrows, `\infty`, `\partial`, `\nabla`.
- Big operators (`\sum`, `\prod`, `\int`, …) and functions (`\sin`, `\log`, `\lim`, …).
- `\text{…}`, `\mathbf{…}`, accents (`\hat`, `\bar`, `\vec`, `\dot`, `\tilde`), and spaces
  (`\,`, `\;`, `\quad`, `\qquad`).

## What is not read yet

Matrices and alignment (`&`, `\\`, `\begin`), `\over` and `\choose`, colors, font
switches other than bold, and line breaking. An unknown command is drawn as its source text,
and the first problem is a `bad-value` warning on `tex`. Input longer than 4,000 bytes or
nested deeper than 32 groups is cut, with a warning.

## Reading aloud

The formula is one element with the math role. Its name is `label` when given; otherwise the
spoken form of the formula, for example "a squared plus b squared equals c squared" or "the sum
from i equals 1 to n of i".
