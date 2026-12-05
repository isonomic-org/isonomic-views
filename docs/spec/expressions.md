# Formula language (views-expr)

Expressions appear between braces in markup: `value={currency(shared.seats * shared.price * 12)}`.

## Syntax

JavaScript-like, deliberately small:

- Literals: numbers, `'text'` or `"text"`, `true`, `false`, `null`, `[lists]`, `{records}`.
- Names: `local`, `shared`, `data`, loop variables, `event` (in actions), lambda parameters.
- Access: `a.b`, `a[0]`, `a["key"]`.
- Operators by precedence (low to high): `??`, `||`, `&&`, `== !=`, `< <= > >=`, `+ -`,
  `* / %`, unary `! -`. Conditional `c ? a : b`.
- Calls to named functions only. Lambdas `x => ...` and `(a, b) => ...` only as arguments.
- Action lists: `;`-separated calls (`parse_seq`).

Parsing never recurses deeper than 48 levels. A parse error says whether the input simply
ended early (`incomplete`), so a streaming caller holds the expression back instead of
reporting it.

## Semantics

- Pure and total: no side effects, no I/O, no unbounded loops. Every evaluation runs under
  `Limits { max_steps, max_list, max_text }`; each node visited and each list element touched
  costs a step. Exceeding a limit is an error value, never a hang or a panic.
- Values: null, boolean, number (f64), text, list, record, date (days since 1970-01-01).
- Missing data is forgiving: a missing field is null, arithmetic with null is null, and most
  functions return null for null input, so a half-streamed view shows blanks, not errors.
- `+` concatenates when either side is text; dates take `date + n` and `date - date`.
- Formatting is fixed to English conventions in this milestone (`1,234.50`, `$`, `Nov 14, 2026`).

## Standard functions

Math, text, lists and aggregates, dates, formatting and logic. The authoritative list with
signatures is `views_expr::FUNCTIONS`, which also generates the function section of the
authoring guide.

`indexOf`, `padStart`, `padEnd` and `repeat` count in characters. `indexOf` gives -1 when
nothing is found, as a position a view can compare. A pad or a repeat longer than
`max_text` is a size error, checked before the text is built.

`title(text)` puts each word's first letter in upper case and the rest in lower case; a word
is a run of letters, digits and apostrophes. `match(text, pattern)` gives the first part of
the text the pattern matches, or null. Patterns have literal characters, `.` (any character
but a line break), classes `[a-z]` and `[^0-9]`, `\d \w \s` and their capitals, `\` before
any other character for that character, `^` and `$`, groups `( )`, `|`, and the repeats
`* + ? {n} {n,} {n,m}`, lazy with a following `?`. There are no captures or look-around. The leftmost match wins, and among
those the one the pattern prefers. A pattern is at most 256 characters, a count at most 100,
and the compiled pattern at most 2,048 steps; a bad pattern is a function error. It runs with
every position of the pattern at once (no backtracking), so the cost is the text times the
pattern, charged to the step budget.

`today()`, `now()` and `formatTime()` read the scope name `$clock` (`views_expr::CLOCK`,
built with `clock_value(seconds, offset_minutes)`), which no view can write. A formula is
still a pure function of its scope: without that name the first two are null. `now()` is
seconds since 1970, so two of them subtract to a length of time, which `duration()` shows.

## Dependencies

`deps(expr)` returns the state paths an expression reads (`shared.seats`), cut at the first
dynamic index and excluding lambda parameters. A formula that calls `today()`, `now()` or `formatTime()`
also depends on `$clock`. The runtime's reactive cache is built on it.
