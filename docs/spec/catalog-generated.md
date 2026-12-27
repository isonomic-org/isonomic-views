# Generated artifacts (views-catalog)

Part of [catalog.md](catalog.md).

- `json_schema()`: JSON Schema (2020-12) for the tree form of a view, one definition per
  component. Literal props are typed; expressions are `{"$expr": "..."}`. The props every element
  accepts, the icons, the tones and the palette are defined once (`$defs/class`, `key`,
  `icon`, `tone`, `color`) and referred to.
- `authoring_guide(examples)`: plain text for a model: rules, every component and prop,
  functions, actions, class utilities, tokens, limits, the diagnostic codes with their
  meanings, and examples from the corpus.

- `authoring_guide_short()`: the short form for a model with little room: the same rules,
  and every component with its props as `name:type` (`*` required, `=` literal only), every
  function and action signature, class pattern, token, the icon count, the limits and the
  diagnostic codes, without descriptions, the icon list or examples. It stays under
  `SHORT_GUIDE_BUDGET` (24 KB) and the long form with the corpus examples under `GUIDE_BUDGET`
  (100 KB); a test of the xtask crate holds both.

`cargo xtask guide` writes the long and short guides, the schema and the icon list to
`target/generated`. They are not committed (each is over the 20 KB file limit);
`docs/generated.sha256` is, with the SHA-256 of each in the format `sha256sum -c` reads, and
the guide task rewrites it. `cargo xtask guide --check` and a test of the xtask crate fail
when it is stale, and under CI `cargo xtask guide` is one of the required checks: it writes
the files for the run and fails when the committed digests do not match, so a change to the
catalog or the corpus that forgets the guide task fails the required checks. The schema is
written with its keys in order. Other tests check that the files are complete and the same
on every run.
