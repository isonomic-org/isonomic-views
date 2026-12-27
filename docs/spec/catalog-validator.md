# Catalog: the validator

Part of the [catalog](catalog.md) spec.

`validate(&Doc)` and `check(src) -> Report { ok, catalog, diagnostics }`. Each diagnostic has
`code`, `severity`, `message`, `span`, `node` and an optional `hint`, and serializes to JSON.
Codes include `root-not-view`, `missing-version`, `unknown-component`, `misplaced`,
`invalid-child`, `bare-text`, `missing-prop`, `unknown-prop`, `bad-value`, `bad-class`,
`literal-required`, `url-not-allowed`, `expr-syntax`, `unknown-name`, `unknown-function`,
`bad-bind`, `bad-action`, and the parser's and limits' codes; the full list with meanings is
`views_ir::CODES` (see the node map page). Hints suggest the nearest valid name. Where the
repair is certain a diagnostic also carries `fixes`, and content rules warn of a button or
field with no name, a heading that skips a level and a password in shared state: see
[catalog-fixes.md](catalog-fixes.md). `validate_artifact` runs once per version of the
artifact in the pane, which keeps the report until the source changes.

`bind` must name a field of `local` or `shared`, or a loop item that stands for a stored row:
the item of a `For` (or the row of a `Table`) whose list is a path through `local`, `shared`
or such an item. Anything else is `bad-bind`: `data` and `request`, a whole scope, a formula,
the index of a loop and the item of a computed list (`filter(...)`, a literal list), whose
writes the runtime refuses. A loop whose `as` or `index` is `local`, `shared`, `data`,
`request` or `event` is `shadowed-name` (a warning): inside the loop the name is the loop
variable, for reads and writes alike. So is a lambda parameter named like one: inside the
lambda the name is the parameter.

`validate` is for a map that may still be streaming. A catalog diagnostic on a node of the
open path waits until that node is complete: the open path is the root if it is not complete,
then its last child if that is not complete, and so on, the nodes the end of the source is
still inside. So a half-written attribute, text or child does not flash an error, and the
root's own diagnostics (`missing-version`, `root-not-view`) wait while the root is open. An
element closed by an ancestor's closing tag (`<Frob>x</Col>`) is not complete but not on the
path either, and is reported. The parser's and the limits' diagnostics are always given. No
prefix of a corpus view raises a catalog diagnostic. `check(src)` and
`validate_complete(&Doc)` treat the source as finished and hold nothing back;
`validate_artifact(&Artifact)` is `validate` while `Artifact::is_streaming` (the last change
was an append) and `validate_complete` after `create`, `replace_source` or `apply_edits`. The
viewer pane uses it. All of them return lists capped by `views_ir::cap`: one mistake in 500
siblings is one diagnostic ending `(and 499 more like it)`.

An event prop is a list of actions (`validate/actions.rs`): each must be a known action with
the right number of arguments and, where it writes, a `local.*` or `shared.*` path
(`bad-action`). A constant tone of `notify` or `confirm` outside `info success warning danger`
is `bad-value`; a `confirm` that nothing follows is a warning.

A `Number` prop written as a literal is a finite number: `max="NaN"`, `"inf"`, `"infinity"`
and `"1e400"` are `bad-value` ("'NaN' is not a number"), and the renderer reads such text as
no value.

The root is one `View` (`root-not-view`); a second root is `extra-root`, content outside it
`outside-root`, and a `View` inside another `nested-view`. A name of one or two letters gets
no nearest-name hint, unless it differs from a valid name only in case (`size="LG"` hints
`lg`).
