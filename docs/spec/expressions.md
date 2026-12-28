# Formula language (views-expr)

Expressions appear between braces in markup: `value={currency(shared.seats * shared.price * 12)}`.

## Syntax

JavaScript-like, deliberately small:

- Literals: numbers, `'text'` or `"text"`, `true`, `false`, `null`, `[lists]`, `{records}`.
  A number is digits with an optional fraction (`12.5`): no exponent, no leading point, and
  a literal too large for a double is a parse error ("number too large"), never infinity.
- Names: `local`, `shared`, `data`, `request`, loop variables, `event` (in actions), lambda
  parameters. The innermost name wins: a lambda parameter, then a loop item or index, then
  the scopes and `event`. A lambda parameter, loop item or index named like a scope or
  `event` hides it there, and the validator warns (`shadowed-name`). A missing field is
  null; a name that no scope has is an error, and its "did you mean" hint looks at the
  parameters and loop names in scope, the scopes and, in an action, `event`.
- Access: `a.b`, `a[0]`, `a["key"]`. A list takes a whole number from 0, or text that reads
  as one in decimal digits, leading zeros and a `+` allowed (`rows['0']`, the path `set` and
  `bind` write); a record takes text.
  Any other key, or a key past the end, gives null.
- Operators by precedence (low to high): `??`, `||`, `&&`, `== !=`, `< <= > >=`, `+ -`,
  `* / %`, unary `! -`. Conditional `c ? a : b`.
- Calls to named functions only. Lambdas `x => ...` and `(a, b) => ...` only as arguments.
- Action lists: `;`-separated calls (`parse_seq`).

Parsing never recurses deeper than 48 levels, and no expression tree is taller than 128 levels
(`MAX_HEIGHT`). The height counts each operator of a chain such as `1 + 1 + 1` or `a.b.c`, so a
formula too long to evaluate safely is a parse error ("expression nested too deeply"), never a
stack overflow. A parse error says whether the input simply
ended early (`incomplete`), so a streaming caller holds the expression back instead of
reporting it. Every cut of a valid formula is either valid or incomplete, also one that ends
on the first half of `==`, `!=`, `=>`, `&&` or `||` (`a =`), or inside the parameters of a
lambda (`map(xs, (v, i)`). A finished formula with a fault (`a b`, `a = b`) is not. The
runtime holds an incomplete formula back (null, nothing reported) only while the node that
holds it is still being written; once the node is complete no more input can finish it, so
it is an `expr-syntax` error like any other (`{local.n +}` in a finished view).
An error of a formula goes with the formula: when an edit takes the prop away or makes it
literal text, the source is cut back to before the prop was written, or the formula is held
back again (its node open once more, or a new unfinished text in an open node), the error
goes, whether the runtime took the change as patches (`Runtime::apply`) or as a whole map
(`set_doc`). The same text written back is reported again. An error drawn over its node's
span moves and grows with the node (`crates/views-runtime/tests/formula_gone.rs`).

## Semantics

- Pure and total: no side effects, no I/O, no unbounded loops. Every evaluation runs under
  `Limits` (`max_steps`, `max_list`, `max_text`; made with `Limits::default()` and the
  `with_*` setters); each node visited and each list element touched
  costs a step. Exceeding a limit is an error value, never a hang or a panic.
- Values: null, boolean, number (f64), text, list, record, date (days since 1970-01-01).
- Missing data is forgiving: a missing field is null, arithmetic with null is null, and most
  functions return null for null input, so a half-streamed view shows blanks, not errors.
  A wrong number of arguments is a fault of the formula, so it is an error whatever the
  values are: `abs(null, 1)` fails as `abs(1, 1)` does. `date` takes one argument or three.
- `+` concatenates when either side is text; dates take `date + n` and `date - date`.
- `null`, `false`, `0`, NaN, `""`, `[]` and `{}` are false where a condition is read (`!`,
  `&&`, `||`, `c ? a : b`, `if`, `filter`, `count`); every other value, `"0"`, `[0]` and any
  date among them, is true. `&&` and `||` give a boolean and skip the right side when the
  left decides. `??` falls through on null only.
- `x / 0` and `x % 0` are a math error for every `x`, `0 / 0` too; other arithmetic follows
  floating point (`pow(10, 400)` is infinite, `sqrt(-1)` is NaN).
- `==` and `!=` never convert: values of different kinds are unequal (`null == false`,
  `0 == false` and `1 == '1'` are false), lists and records compare by content, and NaN
  equals nothing. Comparing lists or records costs a step for every item compared. `<`, `<=`,
  `>` and `>=` order two numbers, texts (by code point), dates or
  booleans; any other pair, null or NaN on either side, is a type error.
- Formats follow the reader's locale, which the host gives (English without one or for a
  language the engine has no data for): see [locale.md](locale.md). A missing number (null or
  NaN) is written as an em dash (—) by `number`, `currency`, `percent` and `compact`, never
  `null` or `NaN`; `plural` writes the number the same way, with its `other` form, and
  `formatDate`, `formatTime`, `formatDateTime` and `relativeTime` write a missing value as the
  same dash.

## Standard functions

Math, text, lists and aggregates, dates, formatting and logic. The authoritative list with
signatures is `views_expr::FUNCTIONS`, which also generates the function section of the
authoring guide.

A character is a Unicode scalar value, never a byte: `len`, `slice`, `indexOf`, `padStart`,
`padEnd`, `repeat` and `split(t, '')` all count them, so `len('é')` and `len('😀')` are 1.
Text is not grouped as a reader sees it: a letter with a combining accent is two characters,
a flag two and a family emoji joined by zero-width joiners five, and `slice` may cut between
them (`slice(s, 0, i) + slice(s, i)` is always `s`). `upper` and `lower` use the full Unicode
case mapping, so `upper('ß')` is `SS` and the length can change. `max_text` counts bytes.
`indexOf` gives -1 when nothing is found, as a position a view can compare.

`title(t)` puts the first letter or digit of each word in upper case and the rest in lower
case, with Unicode's own mappings and no locale rules. A word starts at the start of the text
and after any character that is not a letter, a digit, an apostrophe or a combining mark, so
`title("o'neil-smith")` is `O'neil-Smith` and an accent stays with its letter.

`match(t, pattern)` is true when the pattern occurs in `t`. A pattern is a run of pieces, each
one character class with an optional `?`, `*` or `+`: a character, `.` (any character), `\d`,
`\w` (a letter, a digit or `_`), `\s` (white space), `\` before any other character for that
character, or a set in brackets (`[a-z0-9_]`, `[^,]`). `^` first and `$` last tie it to the
start and the end of the text; without them it matches anywhere, and an empty pattern matches
every text. Groups, alternatives and counted repeats are refused, and so is a pattern of more
than 200 characters (`MAX_PATTERN`): a function error naming what is wrong. The text is read
once, keeping the set of pieces the pattern could be at, so no pattern takes longer than the
text times the pattern; that work counts against the step budget. Inside a formula a
backslash is written twice (`match(t, "^\\d+$")`).

Edge inputs: `replace(t, '', x)` gives `t`; `split(t, '')` gives the characters of `t`,
`split('', '')` an empty list and `split('', ',')` one empty item; `contains`, `startsWith`
and `endsWith` of `''` are true and `indexOf(t, '')` is 0. A text function given null text
gives null (`len(null)` is 0, `text(null)` and `join(null)` are `""`); null in a later text
argument stands for `""`, so `replace(t, 'b', null)` removes every `b`, but a null count or
position (`repeat`, the pads, `slice`) is a type error, as for every number argument.

`random()`, `randomInt(a, b)` and `shuffle(list)` draw from the scope's `$random`, which the
runtime fills only while an action runs, from a generator the host seeds; elsewhere they are
an error (see [runtime-steps.md](runtime-steps.md)). `randomInt` rounds both ends and includes
them, in either order.

`isEmail(t)` trims `t`, then asks for: no whitespace, exactly one `@`, a name before it, and
after it two or more labels split by dots, none empty, the last of two or more characters
(`a@b.co` and `a@b.12` pass, `a@b`, `a@b.c`, `a@b..co` and `a@b.co.` do not). The `email`
rule of a form uses the same check.

Text a formula builds is held to `max_text`: a function or `+` that builds text (`text`,
`upper`, `lower`, `trim`, `padStart`, `padEnd`, `repeat`, `replace`, `join`, `formatDate`,
`formatTime`, `plural`, `currency`, `number`, ...) gives a size error for a result longer than
`max_text` and longer than the longest text it was given; for `repeat`, the pads and
`replace` that is checked before the text is built. A list or record shown as text, by these
functions or by any function that reads text (`split`, `indexOf`, `contains`), stops being
built once it is longer than both the limit and its longest item. So a long text a host passes
in goes through at its length (`coalesce`, `first`, `max`, `trim`, `replace(t, 'a', 'b')`,
`t + ''`, `join([t])`), but nothing grows it further.

`slice(list_or_text, start, end?)` counts in items or characters: a negative position counts
from the end (`slice(l, -1)` is the last item), positions past either end are clamped, a
fraction is cut toward zero, NaN counts as 0, and an `end` at or before `start` gives an empty
part.

`round`, `number`, `currency` and `percent` round by one rule, so they agree: the shortest
decimal text of the number (what Rust's `{}` prints) is rounded a half away from zero.
`round(2.5)` is 3, `round(1.45, 1)` is 1.5, `round(1.005, 2)` is 1.01, `number(2.5)` is `3`,
`currency(0.125)` is `$0.13`. `percent` moves the point two places in that text, so
`percent(0.285)` is `29%`. A number too large to have a fraction is already rounded and comes
back unchanged.
`compact` takes the unit of the rounded value (`999999` is `1M`, not `1000K`); `compact(x,
"long")` spells the unit out as it is read aloud (`1.2 thousand`), the plain spoken form for a
label. Every format writes an infinite number as `∞` with its sign: `compact` gives `-∞`,
`currency` `-$∞`. `currency` takes its decimals from the ISO 4217 code: `¥5`, `$5.00`,
`KWD 5.000`, `CLF 5.0000`; a code it does not know has two. It writes the symbol readers know
for common codes (`$`, `€`, `£`, `¥`, `₹`, `CA$`, `A$`, `CN¥`, `₩`, `R$`, `MX$`, `HK$`,
`NZ$`, `NT$`, `₪`, `₫`, `₱`) and any other code as written, apart from the number
(`CHF 5.00`, `XYZ 3.00`). `plural` writes its count with group marks (`1,234 seats`) and picks
by the count's size, so `plural(-1, "seat", "seats")` is `-1 seat`.
`num(text)` reads digits with an optional sign, point, exponent and thousands commas; other
text, including `NaN`, `inf` and a number too large to hold, is null.

A number shown as text takes its shortest form when that has ten decimals or fewer
(`1234567.891`), else ten places with trailing zeros cut (`0.1 + 0.2` is `0.3`); zero never
shows a sign. `round`, `floor` and `ceil` never give -0 (`ceil(-0.5)` is 0). `clamp(x, lo,
hi)` holds `x` to `hi`, then to `lo`, so `lo` wins when the range is reversed
(`clamp(5, 10, 0)` is 10); a NaN `x` stays NaN and a NaN bound holds nothing.
`coalesce(a, b, ...)` evaluates its arguments in order and stops at the first that is not
null, so a later argument that would fail or cost much is never evaluated.

`min`, `max`, `avg` and `sum` of several values skip a null wherever it stands, as they do
inside a list: `min(null, 3)` is 3. `merge` names the type of the argument that is not a
record: `merge(5, {a: 1})` fails with "merge does not accept number", and a null first argument
gives null while a null
second one is that error. `merge` is shallow: a record in `b` replaces the one in `a`.

`today()`, `now()` and `formatTime()` read the scope name `$clock` (`views_expr::CLOCK`,
built with `clock_value(seconds, offset_minutes)`), which no view can write. A formula is
still a pure function of its scope: without that name the first two are null. `now()` is
seconds since 1970, so two of them subtract to a length of time, which `duration()` shows.
`today()` turns at the reader's midnight: the offset is added before the day is taken, so
at +14:00 and at -12:00 one instant is two different days, while `now()` is the same.

The pickers store text that compares with `<` and `>`: a time of day (`"09:30"`), a day
with a time (`"2027-03-14T09:30"`) and a month (`"2027-03"`). `formatTime()` takes the
first two as well as seconds and shows them as written, in no time zone (`parse_clock`,
`parse_stamp`); other text is a type error. The date functions read the day of a day with
a time, and a month as its first day (`parse_month`), so `formatDate(m, "MMMM yyyy")`
shows a month and `addMonths(date(m), 1)` is the first day of the next.

`date(text)` reads `YYYY-MM-DD`: four, two and two digits, nothing else (no sign, no
one-digit month or day); what follows the day, such as a time, is ignored unless it is
another digit. Other text gives null.

Dates run from 0001-01-01 to 9999-12-31, the years `date(text)` reads. `date(y, m, d)`,
`addDays`, `addMonths`, `date + n`, `date - n` and `today()` give null for a day outside
that range, and for a count that is NaN or infinite; a fraction of a day or month is cut
toward zero. No date arithmetic can overflow, also on a date a host passes in.
A day that does not exist is null (`date('2026-02-30')`, `date(2026, 2, 30)`).
`addMonths` keeps the day where the month has it and clamps it to the month's last day
where not (`addMonths(date(2026, 1, 31), 1)` is 28 February). `duration` shows a negative
length as `0:00`. `formatTime` writes midnight as `12 AM` and noon as `12 PM`; in both
patterns a letter that is no token is written as it is.

`sortBy(list, x => key, desc?)` orders keys of any kind and never fails: numbers, then text,
dates, true and false, then other values (lists and records, kept in their order), each kind
in its own order. `desc` reverses that order. A key that is null or NaN, a missing field,
comes last either way. Items with equal keys keep their order.

## Dependencies

`deps(expr)` returns the state paths an expression reads (`shared.seats`), cut at the first
dynamic index and excluding lambda parameters. A formula that calls `today()`, `now()` or
`formatTime()`
also depends on `$clock`. The runtime's reactive cache is built on it.
