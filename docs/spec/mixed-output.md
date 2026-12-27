# Mixed output: views in a message of prose (views-markup)

A model's reply may mix prose and views. `views_markup::Envelope` finds the views while the
reply streams, so the chat side can show the prose as prose and hand each view to the engine.

## The envelope

- A view starts at a line that opens a fence marked `view`:

  ````text
  ```view
  <View version="0.1">…</View>
  ```
  ````

  It ends at the fence's closing line (as many or more of the same marks, nothing else).
- A fence with another mark, or none, whose first line that is not blank starts with `<View`
  is a view too: the fence a model added around a view is stripped.
- Outside any fence, a line that starts with `<View` (then a space, `>` or `/`) starts a bare
  view, which ends right after `</View>`; the rest of that line is prose again.
- Inside any other fenced code block nothing starts a view, so a view quoted in an example
  stays prose.
- The fence lines are neither prose nor view: nothing of the prose reaches a view, and nothing
  of a view reaches the prose.
- A view still open when the reply ends is closed by the end (`Close { closed: false }`); the
  parser closes what is left open, as for any prefix.
- A reply may hold any number of views, one after another.

## Streaming

`Envelope::push(chunk)` takes chunks of any size and gives the pieces now certain:
`Prose(text)`, `Open`, `View(source)` and `Close { closed }`. Prose and view source stream as
they arrive; only a line that could still open or close a view (the start of a fence, `<Vi` at
a line start, the start of `</View>` in a bare view) is held back until it is decided.
`Envelope::finish()` gives what is left. Cut anywhere, a reply gives the same pieces joined as
it does whole. `split_message(text)` and `views_in(text)` do the same for a whole reply.

The [repairs](catalog-fixes.md#repairs) use the same rules to take a single view out of the
prose or fence a model put around it.
