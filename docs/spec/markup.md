# Markup and the streaming parser (views-markup)

## Grammar

```
element   = "<" Name attr* ( "/>" | ">" child* "</" Name ">" )
attr      = name ( "=" ( "\"text\"" | "'text'" | "{" expression "}" ) )?
child     = element | text | "{" expression "}" | "<!--" comment "-->"
```

- Tag names are case-sensitive. A bare attribute means `true`.
- Every node has a byte span in the source: an element from its `<` to the end of its closing
  tag (or of the input), an expression from `{` to `}`, text from its first byte to its last.
  Inside an element, a span can include a comment directly after the node (no whitespace
  between); at the top level it never does. A text span includes the comments inside it.
- Text: whitespace runs, line breaks included, collapse to one space; whitespace-only runs
  are dropped; a single boundary space is kept (so `Total: {x}` keeps its gap, also when the
  text goes on to the next line). Whitespace alone between two children leaves no text node;
  the runtime reads the gap between their spans as one space when it builds text. A comment
  inside text is skipped and the text goes on after it as one node, so a comment adds nothing
  and whitespace beside it stays in the text: `ab<!-- c -->cd` reads `abcd`,
  `a<!-- c --> <!-- d -->b` reads `a b`. A gap next to a text node therefore holds only
  comments and adds no space (`ab<!-- c --><Strong>cd</Strong>` reads `abcd`). A comment
  right after an element or an expression (no whitespace between) joins that node's span, so
  between two of them a comment adds nothing either (`{1}<!-- c -->{2}` reads `12`), while
  whitespace beside it still reads as one space (`{1}<!-- c --> {2}` reads `1 2`). Only
  ASCII whitespace is trimmed at the ends of read text.
  Whitespace here is space, tab, line feed, carriage return and form feed, as in HTML.
  Entities: `&lt; &gt; &amp; &quot; &apos; &lbrace; &rbrace; &nbsp;`. Any other space, such as
  a no-break space (`&nbsp;` or the character U+00A0, U+2007 or U+202F) or an ideographic
  space (U+3000), is kept as it is and never collapses.
- Expression braces are matched across nested brackets and string literals. A bracket closed
  by the wrong one (`{a)}`, `{f(a]}`) is malformed: the expression is dropped with a
  `wrong-bracket` error and scanning goes on after that bracket, or after a `}` that follows
  it (spaces allowed).
- Attributes: a name set twice keeps the last value, with a `duplicate-attribute` warning;
  reading a tag is linear in its number of attributes. An unquoted value (`href=a/b`) is
  dropped with one `unquoted-value` error over all of it: it ends at whitespace, `>` or the
  `/>` that closes the tag, so a `/` inside a path or URL is part of it. A value with no name
  (`="x"`, `={a b}`) is one `bad-attribute` error over the `=` and the whole value, and adds
  no attribute. An empty or blank expression value (`min={}`) is dropped with an
  `empty-expression` warning over the braces, as an empty child expression is.
- Line ends: CR LF and a lone CR read as LF in text that keeps its whitespace, in literal
  bodies and in quoted attribute values; to an expression, CR is whitespace. A byte-order
  mark at byte 0 is skipped; one anywhere else is an ordinary character, as is NUL.

## Never failing

`parse(src)` returns a tree for every input, including every prefix of a document:

| At the end of the input | Behaviour |
| --- | --- |
| Inside a tag name (`<Sli`) | The element is held back. |
| Inside an attribute or its value | The element is shown with its complete attributes; the partial one is held back. Its span, and its open ancestors', reach the end of its last complete attribute. |
| Inside `{expression}` text | Held back. |
| Inside a closing tag | Ignored; the element stays open. |
| `<!` or `<!-` | Held back: it may become a comment. |
| Inside text, or a literal body | Shown, marked not complete: more of it may follow. |
| Open elements | Closed, with an `unclosed-tag` warning. |

Malformed input becomes diagnostics with byte spans (`stray-close`, `unquoted-value`,
`stray-lt`, `duplicate-attribute`, `bad-attribute`, `too-deep`, `empty-expression`,
`wrong-bracket`). A closing tag that matches an ancestor closes everything above it. Nesting
deeper than 128 is ignored with `too-deep`, self-closing tags included.
The scanner is iterative and linear, so hostile input cannot overflow the stack.

## Streaming

`Stream` parses a source that grows at the end. The scanner's state (open elements with their
final children, final top-level nodes, diagnostics) persists between calls; whatever the end of
the input cut off is kept apart and scanned again from its first byte when more arrives, so
each call costs the new text plus the construct that was cut off. `parse` is a stream fed once,
and tests check that a stream fed in random chunks shows the same tree as `parse` at every
step.
