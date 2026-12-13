# Renderer: odd text, streamed Markdown, `Kbd` and `Badge`

## Empty text

A `Text` or `Heading` with no text (no children, only spaces, only expressions that give
nothing) draws nothing and takes no line and no gap, so what follows sits where it would if
the node were absent. It keeps its node ID and shows when its text comes. Words around an
expression that gives nothing keep one space between them, as they do around an empty inline
tag. A word wider than its column breaks inside the column; emoji, combining marks and mixed
scripts on one line keep one line height and whole graphemes in selection and copy.

## Markdown while it streams

While a `Markdown` node is not complete (its closing tag has not come), its body is drawn
settled (`views_runtime::markdown::settle`). What the end of the text so far leaves open is
closed: a fence, `**`, `*`, `__`, `_`, `~~` and a code span. What cannot be shown yet is held
back: an opener with nothing after it, an image, a table row that is not a whole row yet, a
table with no separator row yet, a closing fence still being written, a trailing backslash. An
open link (`[words` or `[words](tar`) shows its words as plain text. Only the last block
(after the last blank line outside a fence) is touched, and only by closers or by holding back
its end, so no frame shows raw syntax and text above never moves. Settling a settled body
changes nothing; a complete body is drawn as written.

## Kbd

A `Kbd` reads its text as keystrokes separated by spaces, the keys of each separated by `-` or
`+`, with spaces around a separator ignored (`Ctrl + K` is `ctrl+k`). A `-` or `+` where a key
is expected is that key: `ctrl--` is control and minus, `-` alone is minus. Each key gets a
cap, and the keystrokes of a sequence stand a little apart. Modifiers and named keys show a
symbol (⌘ ⇧ ⌥ ⌃ ↵ ⌫ ⌦ ⇥ and the arrows; `esc`), a letter shows in capitals, and any other name
with a capital first letter. The shortcut is one element with the label role, named in words:
"Control Shift P", and a sequence as "Command K, Command S".

## Badge

In a row narrower than its text a `Badge` shrinks, keeps to
one line and ends in an ellipsis; it never draws past the row.
