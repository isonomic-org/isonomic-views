# Locale, zones and the host's context

Part of the formula language spec ([expressions.md](expressions.md)) and the runtime spec
([runtime.md](runtime.md)).

## The host's context

`Host::context()` gives a `HostContext`, asked once per frame by `Runtime::tick()`:

| Field | Meaning | Left open |
| --- | --- | --- |
| `locale` | the reader's language tag, such as `de-CH` or `pt_BR.UTF-8` | English |
| `time_zone` | the zone's name, such as `Europe/Paris`; the offset comes with `Host::time` | no name |
| `dark` | shown dark rather than light | what the app shows |
| `text_scale` | sizes times this (2.0 is 200 percent), held to 0.5–3; not a number is left open | what the app shows |
| `reduce_motion` | transitions end at once | what the app shows |
| `words` | the engine's own words in the reader's language, by key | English |

A change is seen in the next frame: every formula that reads the locale, the zone or the
`host` scope is worked out again, and the renderer sets the look, text scale and reduced
motion the host asked for once per change (see
[renderer-presentation.md](renderer-presentation.md)). Granted capabilities stay one
method of `Host` each, every one denied by default. Direction is set by the app.

## The `host` scope

A view reads a small part of the context, read-only: `host.locale` (the tag as the host gave
it, `en` without one), `host.language` (the language the engine writes in, `en` for a tag it
has no data for), `host.dark`, `host.textScale`, `host.reducedMotion` and `host.timeZone`
(null without a name). Where the host leaves `dark`, `textScale` or `reducedMotion` open,
the scope says what the renderer shows (`Runtime::shown_as`). `set(host.dark, true)` is
refused like any other write outside `local`, `saved` and `shared`; a loop variable or
parameter named `host` hides it and is warned about.

## Formats by locale

`number`, `currency`, `percent`, `compact`, `formatDate`, `formatTime` styles,
`formatDateTime`, `relativeTime` and `plural` write by the reader's locale; `views_expr::Locale`
does the same for a caller. A tag finds the data of its region first (`de-CH`, `en-GB`,
`es-419`), then of its language (`de`), else English; a script subtag is skipped, except that
Chinese in traditional characters (`zh-Hant`, `zh-TW`, `zh-HK`, `zh-MO`) is written in English
until there is data for it, rather than in simplified characters. The data is
built in, from the Unicode CLDR, for English (US, GB, IN, CA, AU), German (and CH, AT),
French (and CA, CH), Spanish (and MX), Italian, Portuguese (BR and PT), Dutch, Swedish,
Polish, Russian, Turkish, Japanese, Chinese, Korean and Hindi. Calendars other than the
Gregorian are out of scope; so is right-to-left layout of the formats.

- Numbers take the locale's decimal and group marks (`1.234,5`, `1 234,5`, `1’234.5`), its
  grouping (`12,34,567` in Hindi), the least digits before a first group (Spanish and Polish
  write `1234` but `12 345`) and its minus sign.
- `currency(x, code, decimals?)` places the symbol and the minus as the locale does
  (`-$5.00`, `-5,00 €`, `€ -5,50`), uses the locale's own symbol for its home currency
  (`kr`, `zł`, `R$`) and the code where it has none, apart from the number (`XYZ 3.00`), as it
  was written (a `#` or `-` in it stays). A locale may write negative amounts its own way
  (`CHF-5.00` in Swiss German). Decimals come from the ISO 4217 code unless given.
- `percent` and `compact` take the locale's pattern and units (`25 %`, `%25`, `2,5 Mio.`,
  `1.2万`, `1 अ॰`); `compact(x, "long")` spells the unit out with the right plural form
  (`2 Millionen`, `5 тысяч`). A language with no short unit for thousands writes them whole,
  four digits without a group mark (`1234` in German and Italian).
- `formatDate(d, style)` takes `short`, `medium` (the default), `long` or `full`, in the
  locale's order and names; a pattern of tokens uses the locale's month and day names, and a
  month next to a day, full or short, takes the form a date writes (`14 марта`, `14 мая`). Text in single quotes is kept
  as written; `''` is a quote, and one that is never closed is kept.
- `formatTime(t, "short" | "medium")` is the locale's time of day (`1:00 PM`, `13:00`,
  `오후 1:00`); the default stays `HH:mm`, and `a` writes the locale's AM and PM.

## Plurals

`plural(n, one, many)` picks `one` when `n` is in the locale's category `one` (1 in English,
0 and 1 in French), else `many`. `plural(n, {one, few, many, other, zero, two, "=0"})`
picks by the locale's CLDR rule; `other` stands in for a category the record lacks, an exact
`"=n"` key wins and is the whole wording, and `#` in the text stands for the number, which is
otherwise put in front. The number is written by the locale (`1,5 pliku`); a missing count
(null or NaN) is an em dash with the `other` form. Text is never read as markup.

French, Spanish, Italian and Portuguese put whole millions in `many` (`1 000 000 de
fichiers`); a record without `many` falls to `other`. A language the engine has no number or
date data for still picks by its own rule: Arabic has `zero`, `one`, `two`, `few` and `many`,
Ukrainian and Belarusian follow Russian, and languages without plural forms (Thai, Vietnamese,
Indonesian, Chinese in traditional characters) take `other`. A language the engine knows no
rule for picks by English's.

## Date-times and zones

`formatDateTime(t, pattern?)` shows a moment in the reader's zone. `t` is `now()` style
seconds, a date, or text `2027-03-14T09:30` with seconds, a fraction and a zone (`Z`,
`+02:00`, `+0200`, `+02`) as it may have. Text without a zone is the reader's own local time,
shown as written. Text in a zone that is not the reader's is moved into the reader's, and the
reader's zone is named after it (`14 mars 2027 10:30 GMT+1`) so it is not taken for the time
it was written in. Styles are those of `formatDate`, with the locale's time after the date;
`long` adds the zone as `GMT+1`, `full` its name. Pattern tokens are those of `formatDate`
and `formatTime`, and `z` (`GMT+1`), `zzzz` (the host's zone name, else `GMT+1`) and `xxx`
(`+01:00`). The offset is the clock's, the reader's offset now: a moment across a change of
summer time is shown with today's offset.

## Relative time

`relativeTime(t)` writes how long from now, by the host's clock, in the largest whole unit:
`now` under a second, then seconds, minutes, hours, days, weeks, months (30 days) and years
(365 days), rounded toward zero (`3 minutes ago`, `in 2 days`, `vor 2 Tagen`, `5 минут назад`).
A date counts whole days from the reader's today (`today`, `3 days ago`). It is null without a
clock.

## Missing values

Every format writes null as an em dash: `number`, `currency`, `percent`, `compact`,
`plural`, `formatDate`, `formatTime`, `formatDateTime` and `relativeTime`. The ones that take
a number write NaN as an em dash too; `formatDate` takes no number, so NaN is a type error
there, as any other number is.

## The engine's words

The renderer's own words (the empty states of a table and a chart, page buttons, the pickers'
prompts, Close, Dismiss, Search, Clear, OK and Cancel of a question, the notice of a view cut
short, the line under a list cut at the list limit) come from `HostContext::words` by the keys
in `views_runtime::WORDS`, each with its English text; a key the host leaves out or blank is
English. `list.cut` holds `{shown}` and `{all}`, which are written as numbers of the locale. A
view's own text, such as a table's `empty`, wins over them.

A `Stat`'s value and change, a calendar's title, weekdays and the days it reads out, and a
month picker's months follow the locale too. Not yet in the reader's language: a field's
messages other than a required field's (`Use at least 3 characters.`, and the month in a
month field's message), a calendar's step buttons and its count of a day's events, a
gallery's Previous picture and Next picture buttons and its `N of M` count, and a timeline's
`Nothing has happened yet.` when it has no events.

## Accessibility

The spoken form of a format is its text: a percent is read as a percent, and
`compact(x, "long")` gives the plain spoken form of a compact number. The language of the
content is `host.language` for the view and `Runtime::locale()` for the host; the component
library has no way to mark a language on the accessibility tree, so the window does not say
it.
