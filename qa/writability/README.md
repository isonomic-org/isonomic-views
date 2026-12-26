# Writability

How well a model writes views from the authoring guide, measured the same way every time.

- `briefs/<name>.md`: one request in plain words. Header lines before `---`: `needs:` the tags
  the answer must use, `a11y: yes` to check that fields and icon buttons are labelled and
  images have alt text.
- `answers/<catalog version>/<brief>/<n>.txt`: the replies collected for the brief, one file
  per run. A reply may have prose or a fence around the view. Several runs per brief smooth
  over a model giving different replies each time. The set for catalog 0.1 was written by
  hand to start the table, including one reply with a common mistake.
- `scores.tsv`: per catalog version and brief, how many answers there are, how many pass, are
  valid as written, are valid after the safe repairs and run without an error, and their mean
  length in tokens (about one per four bytes). `cargo xtask writability` writes the rows for
  the current version and keeps the others; the tests fail when the rows are out of date.
- `uncovered.txt`: the components that had no brief when this check began. Every other
  component needs a brief here, so a new component ships only with briefs that pass.

An answer passes when exactly one view is found in it, it validates with no error as written,
the runtime evaluates it with no error (with a host that grants nothing), it uses every tag
the brief needs, and it meets the accessibility expectations. A brief passes when at least 80%
of its answers pass.

## Collecting answers

Nothing here calls a model. To collect a new set, send each brief's request together with the
authoring guide (`cargo xtask guide` writes it to
`target/generated/authoring-guide.txt`) to the model, several times, and save each reply
unchanged as `answers/<catalog version>/<brief>/<n>.txt`. Then run `cargo xtask writability`
and commit the files with the new rows.
