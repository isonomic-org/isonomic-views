// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The table of standard functions.

/// Every standard function: name, signature, one-line description. The authoring guide is
/// generated from this table, so keep it in step with `call`.
pub const FUNCTIONS: &[(&str, &str, &str)] = &[
    // math
    ("abs", "abs(x)", "Absolute value."),
    (
        "round",
        "round(x, digits?)",
        "Round to `digits` decimal places (default 0).",
    ),
    ("floor", "floor(x)", "Round down."),
    ("ceil", "ceil(x)", "Round up."),
    ("sqrt", "sqrt(x)", "Square root."),
    ("pow", "pow(x, y)", "x to the power y."),
    ("clamp", "clamp(x, lo, hi)", "Limit x to the range lo..hi."),
    ("min", "min(a, b, ...) or min(list, f?)", "Smallest value."),
    ("max", "max(a, b, ...) or max(list, f?)", "Largest value."),
    (
        "sum",
        "sum(list, f?)",
        "Total of a list, optionally of f(item).",
    ),
    (
        "avg",
        "avg(list, f?)",
        "Mean of a list, optionally of f(item); null when empty.",
    ),
    (
        "count",
        "count(list, f?)",
        "Number of items, optionally only those where f(item) is true.",
    ),
    // text
    (
        "len",
        "len(x)",
        "Length of a text in characters (Unicode scalars), or of a list.",
    ),
    ("upper", "upper(text)", "Upper case."),
    ("lower", "lower(text)", "Lower case."),
    ("trim", "trim(text)", "Remove surrounding spaces."),
    (
        "contains",
        "contains(text_or_list, x)",
        "Whether x occurs in the text or list.",
    ),
    (
        "startsWith",
        "startsWith(text, prefix)",
        "Whether text starts with prefix.",
    ),
    (
        "endsWith",
        "endsWith(text, suffix)",
        "Whether text ends with suffix.",
    ),
    (
        "isEmail",
        "isEmail(text)",
        "Whether text, trimmed, looks like an email address: no whitespace, one @, a name before it, \
         and after it two or more dot-separated labels, none empty, the last of two or more characters.",
    ),
    (
        "replace",
        "replace(text, find, with)",
        "Replace every occurrence; an empty find leaves the text as it is.",
    ),
    (
        "split",
        "split(text, sep)",
        "Split text into a list; an empty sep gives its characters.",
    ),
    (
        "indexOf",
        "indexOf(text_or_list, x)",
        "Position of the first x, counting from 0 (characters in a text); -1 when absent.",
    ),
    (
        "padStart",
        "padStart(text, length, fill?)",
        "Text widened to length characters by fill (default a space) in front: padStart(7, 3, \"0\") is \"007\".",
    ),
    (
        "padEnd",
        "padEnd(text, length, fill?)",
        "Text widened to length characters by fill (default a space) after it.",
    ),
    ("repeat", "repeat(text, n)", "The text n times over."),
    (
        "title",
        "title(text)",
        "Each word's first letter in upper case, the rest lower: title(\"ada LOVELACE\") is \"Ada Lovelace\".",
    ),
    (
        "match",
        "match(text, pattern)",
        "Whether the pattern occurs in the text: characters, ., \\d \\w \\s, [sets], ? * +, ^ and $. No groups.",
    ),
    (
        "join",
        "join(list, sep?)",
        "Join a list into text (default separator \", \").",
    ),
    ("text", "text(x)", "Any value as text."),
    (
        "plural",
        "plural(n, one, many)",
        "\"1 seat\" / \"3 seats\" style wording.",
    ),
    // lists
    ("map", "map(list, x => ...)", "Transform each item."),
    (
        "filter",
        "filter(list, x => ...)",
        "Keep items where the function is true.",
    ),
    (
        "find",
        "find(list, x => ...)",
        "First item where the function is true, or null.",
    ),
    ("any", "any(list, x => ...)", "Whether any item matches."),
    ("all", "all(list, x => ...)", "Whether every item matches."),
    (
        "sortBy",
        "sortBy(list, x => key, desc?)",
        "Sorted copy by key.",
    ),
    ("reverse", "reverse(list)", "Reversed copy."),
    ("first", "first(list)", "First item or null."),
    ("last", "last(list)", "Last item or null."),
    (
        "slice",
        "slice(list_or_text, start, end?)",
        "Part of a list or text; a negative position counts from the end.",
    ),
    (
        "range",
        "range(n) or range(a, b)",
        "Numbers a..b-1 (bounded by the list limit).",
    ),
    (
        "unique",
        "unique(list)",
        "Distinct items, first occurrence kept.",
    ),
    ("keys", "keys(record)", "Field names of a record."),
    ("values", "values(record)", "Field values of a record."),
    ("merge", "merge(a, b)", "Record with b's fields over a's."),
    // dates
    (
        "date",
        "date(\"2026-03-01\") or date(y, m, d)",
        "A calendar date. Text \"2026-03\" gives the first day of that month.",
    ),
    ("year", "year(d)", "Year of a date."),
    ("month", "month(d)", "Month of a date, 1-12."),
    ("day", "day(d)", "Day of the month."),
    ("weekday", "weekday(d)", "Day of the week, 0 = Monday."),
    ("addDays", "addDays(d, n)", "Date n days later."),
    (
        "addMonths",
        "addMonths(d, n)",
        "Date n months later, clamped to month end.",
    ),
    (
        "daysBetween",
        "daysBetween(a, b)",
        "Whole days from a to b.",
    ),
    (
        "today",
        "today()",
        "The reader's date today (null without a clock).",
    ),
    (
        "now",
        "now()",
        "Seconds since 1970 at this frame; subtract two to get a length of time.",
    ),
    (
        "formatTime",
        "formatTime(t, pattern?)",
        "Time of day of now() style seconds, or of text like \"09:30\" or \"2027-03-14T09:30\"; tokens HH H hh h mm ss a (default \"HH:mm\").",
    ),
    (
        "duration",
        "duration(seconds)",
        "A length of time as 4:05 or 1:02:05.",
    ),
    // chance: only in an action, from a generator the host seeds
    (
        "random",
        "random()",
        "A number from 0 up to 1, drawn when an action runs.",
    ),
    (
        "randomInt",
        "randomInt(a, b)",
        "A whole number from a to b, both included, drawn when an action runs.",
    ),
    (
        "shuffle",
        "shuffle(list)",
        "The list in a random order, drawn when an action runs.",
    ),
    // formatting and logic
    ("number", "number(x, decimals?)", "1,234.5 style number."),
    (
        "currency",
        "currency(x, code?, decimals?)",
        "$1,234.00 style money (default USD).",
    ),
    ("percent", "percent(fraction, decimals?)", "0.25 → 25%."),
    ("compact", "compact(x)", "1200 → 1.2K."),
    (
        "formatDate",
        "formatDate(d, pattern?)",
        "Pattern tokens yyyy MMMM MMM MM dd d EEEE EEE (default \"MMM d, yyyy\").",
    ),
    ("if", "if(cond, a, b)", "a when cond is true, else b."),
    (
        "coalesce",
        "coalesce(a, b, ...)",
        "First value that is not null.",
    ),
    (
        "num",
        "num(x)",
        "Text or boolean as a number; null if not a number.",
    ),
];
