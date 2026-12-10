# Changelog

All notable changes to Isonomic Views. Versions follow semantic versioning; every crate in the
workspace shares one version.

## Unreleased

### Breaking

- `views_catalog::Children` has a new variant `Styled` and is now `#[non_exhaustive]`, so later
  policies do not break a host: a `match` over it outside the catalog needs a `_` arm.
  Before: `enum Children { None, Text, Inline, Any, Only(..) }`, matched exhaustively; after:
  `#[non_exhaustive] enum Children { None, Text, Inline, Styled, Any, Only(..) }`, matched with
  a `_ => ..` arm. `Badge` and `Button` children are `Styled` (were `Text`), `Callout` is
  `Inline` (was `Text`), `List` is `Inline` (was `None`), `Stat` is `Only(["Chart", "Label"])`
  (was `Only(["Chart"])`).
- `style::callout_accent(t)` is replaced by `style::callout_colors(t, tone)`, which gives the
  text, fill and border of every tone.
- `Limits` (`views_ir`, re-exported by `views-gpui`) and `views_expr::Limits` are
  `#[non_exhaustive]`, so a new limit is not breaking; each field has a `with_*` setter.
  Before: `Limits { max_nodes: 10, max_render_us: 8_000, ..Limits::default() }`; after:
  `Limits::default().with_max_nodes(10).with_max_render_us(8_000)`. For expressions, before:
  `views_expr::Limits { max_steps: 5, ..Default::default() }`; after:
  `views_expr::Limits::default().with_max_steps(5)`. Fields stay public to read.
- `Time` is `#[non_exhaustive]` and made with `Time::new`. Before:
  `Some(Time { seconds, offset_minutes })` from `Host::time`; after:
  `Some(Time::new(seconds, offset_minutes))`.
- `Edit` is `#[non_exhaustive]`. Before: `Edit { find: "a".into(), replace: "b".into() }`;
  after: `Edit::new("a", "b")`.
- `FixtureHost` is `#[non_exhaustive]`. Before:
  `FixtureHost { contained: true, ..FixtureHost::default() }`; after:
  `FixtureHost::default().contained()` (also `with_data`, `with_result`, `with_slot`,
  `with_image`, `with_later`, `with_time`). Its fields stay public to read.
- These enums are `#[non_exhaustive]`, so a variant added later is not breaking:
  `views_expr::{Value, Expr, ErrorKind}`; `views_markup::{Node, AttrValue, Severity, Cut}`;
  `views_ir::{Kind, Severity, Patch, EditError}`; `views_runtime::{HostError, Reply, Tone,
  Problem}`; `views_catalog::{Category, Type, Utility}`. A `match` over one outside its crate
  needs a `_` arm. Before:
  `match d.severity { Severity::Error => .., Severity::Warning => .., Severity::Info => .. }`;
  after: `match d.severity { Severity::Error => .., Severity::Warning => .., _ => .. }`. The
  same for `Value`: before, `match v { Value::Null => .., /* every kind */ Value::Date(d) => .. }`;
  after, the last arm is `_ => ..`.
- Structs a host reads but does not build are `#[non_exhaustive]`, so a field added later is
  not breaking: `views_expr::{ParseError, EvalError}`; `views_markup::{Element, Attr, Text,
  ExprChild, Diagnostic, Document}`; `views_ir::{Node, Doc, NodeData, Diagnostic}`;
  `views_runtime::{Ask, Delta, HostImage, Request, SlotRequest, Series, ChartData, Run,
  RunStyle}`; `views_catalog::{Prop, Component, Report}`; `views_gpui::style::Tokens`. Their
  fields stay public to read; a pattern names the fields it wants and ends with `..`. Before:
  `let HostImage { name, bytes } = image;`; after: `let HostImage { name, bytes, .. } = image;`.
  To build one in a test, before: `Diagnostic { code: "x".into(), severity, message, span: None,
  node: None, hint: None }`; after: `Diagnostic::new("x", severity, message)` (with `.at(span)`,
  `.on(&node)`, `.hint(..)`, as before). Likewise `Node::new(id, kind, tag)`,
  `NodeData::new(id, kind, tag)`, `Request::new(ticket, name, &args)` and
  `SlotRequest::new(node, inst, name)`, then set the public fields; `Node::new`,
  `NodeData::new`, `Request::new` and `SlotRequest::new` are new. Before: `Run { text, style: RunStyle::default() }`; after: compare
  `run.text` and `run.style`.
- Hooks for tests and the report are `#[doc(hidden)]` and outside the stable API (they stay
  callable): on `ViewPane`, `timers`, `overlay_counts`, `open_dialogs`, `open_popovers`,
  `contained_notes_shown`, `contained_popups`, `table_view`, `month_year`, `field`, `ringed`
  and the element-ID helpers `opener_id`, `chart_key_id`, `month_part_id`, `swatch_id`,
  `hover_id`, `table_part_id`, `table_text_id`; the types `LinkLook`, `TablePart`,
  `TableView`, `MonthPart` and `ComboEntity`; the module `views_gpui::fixtures`; and
  `Runtime::evals`. Before: a host called them as documented API; after: a host should not
  rely on them across minor releases.

### Added

- A `Link` inside a sentence takes the keyboard focus in document order; Enter follows it; a
  focus ring from the `ring` token shows while the keyboard moved the focus.
- Copying table rows gives a tab between cells and a line break between rows.
- Select all (Cmd+A or Ctrl+A) while the view, not a field, has the focus selects all of the
  view's selectable text; `ViewPane::select_all_text` does the same for a host.
- `ignored-prop` on a `Grid` with `tracks` that also sets `cols` or `min`, or whose cell has
  a `col-span-N` or `row-span-N` class: the tracks set the columns, so these do nothing.
  A `tracks` that is not a list of shares is only a `bad-value`: the grid then uses `cols`
  and `min`.
- A `Tooltip` shows on keyboard focus of its children, hides on Escape and on a press, and wraps
  a long text.
- A `Dialog` moves the focus to its first control when it opens and gives it back to what had
  it when it closes.
- A contained menu or list jumps to the next row starting with a typed letter; a contained
  menu's button takes the focus back on Escape and after a choice.
- `ViewPane::popup_id` (hidden, for tests): the element of an open popover's content or a
  tooltip's box.
- `Table filter`: keeps the rows whose shown cell text contains the text, ignoring case and
  outer spaces; sort, pages and totals apply after it, and "No rows match." shows when none do.
- Rows by keyboard in a `Table` with `onRowClick`: Up, Down, Home, End and Enter, with a focus
  ring after keyboard input; the current row follows its `key`.
- `Column total` (`sum`, `avg`, `min`, `max`, `count`), also in `columns` records: a totals row
  over the filtered rows.
- `Table height`: the rows scroll under a header (and over a totals row) that stay.
- `views_runtime::{cell, cell_text, filter_text, keeps, Total}`; `style::Tokens::ring`.
- `Runtime::apply(next, patches)` takes a change as the patches an `Artifact` returned with
  its new map: only the nodes they name are copied and looked at, with the same result as
  `Runtime::set_doc(next)`.
- Inline tags (`Strong`, `Em`, `Underline`, `Strike`, `Mono`, `Link`) inside `Callout`, inside
  `List` (its children are each item's text, with `item` and `index` in scope) and inside a
  table `Column` of text and inline tags (one paragraph per cell). New child tags `Title` (a
  `Card`'s heading) and `Label` (a `Stat`'s label) take inline tags in place of the plain
  prop. `Badge` and `Button` take the style tags, never a `Link`.
- `Children::Styled`, `STYLE_TAGS` and the schema's `$defs/styled`; the diagnostic code
  `ignored-prop` (a prop a child takes the place of); `Runtime::list_frames`.
- `ViewPane::ringed` (a hook for tests, `#[doc(hidden)]`): whether the last frame drew a
  field's control with the invalid look.
- `with_*` setters for every field of `Limits` and of `views_expr::Limits`; constructors
  `Time::new`, `Request::new`, `SlotRequest::new`, `Node::new` and `NodeData::new`.
- The diagnostic code `unknown-markup` (warning): markup the parser reads but the node map
  builder does not, such as a kind of node or attribute form added to the parser later; it is
  ignored.
- `Runtime::fit_text`, `Runtime::max_text` and `views_runtime::cut_text`: the text limit
  applied to a value before it is stored.
- A digit key sets a focused `Rating` to that many stars.
- In a contained pane the lists of a `Combobox` and of a multiple `Select` have a search field
  that narrows their options; the keys start on the first option left and move along them,
  Enter picks and Escape closes, giving the focus back to the opener. (A multiple `Select` in
  the window still has no search box.)
- The validator warns of an unknown `icon` in the item records of a `List` written as a
  constant (`bad-value`, as for `Icon name`).
- A refused picture in a `Markdown` body shows its alt text in muted type where the picture
  would be.
- `ViewPane::contained_rows`, `contained_active` and `contained_search_text` (hooks for
  tests, `#[doc(hidden)]`): the open contained list's rows, the row the keys are on and its
  search text.

### Changed

- A `Row`, `Col`, `Card` or `Grid` with `max-h-N` scrolls its content with the wheel once
  it reaches the cap (was cut off with no way to reach the rest).
  In a column a capped box no longer shrinks below its height, so a capped box inside
  another keeps its height and the wheel past its end moves the outer one. In a `Row` or
  `Stack` it still shrinks in width, so capped boxes side by side share the row.
- A `Grid` without `tracks` runs an `onHover` written on it, as a `Row` or `Col` does. The
  validator still reports `onHover` on a `Grid` as `unknown-prop`.
- An open `Popover` closes when its button goes wholly out of sight.
- A table column's key with dots follows a path when the row has no field of that exact name
  (was a blank cell); sort reads it the same way. A table's "N rows" note counts the rows a
  filter kept.
- The minimum Rust version is the pinned toolchain, 1.98 (was a declared 1.90 that no crate
  took and nothing tested); every crate now inherits the workspace `rust-version`.
- `Runtime::apply` takes the whole map, as `set_doc` does, when a patch is of a kind it does
  not know.
- The view pane hands the runtime each change as patches instead of a copy of the whole node
  map, so a streamed chunk costs in proportion to what it changed, not to the size of the view.
- `Callout` text and title are selectable, in their place between other text, and the callout
  has the role `note`; it is drawn by the engine in the alert's layout and tone colours.
- `Stat`'s `label` is no longer required in the schema: a `Label` child may take its place; the
  validator still reports a stat with neither.
- The schema writes the props every element accepts (`class`, `key`) once, as `$defs/class`
  and `$defs/key`, and each component's props refer to them with `$ref`; what validates is
  unchanged, and the schema is about 17 KB smaller (245 KB of its 256 KB budget). A host that
  reads a prop's `description` from the schema follows that `$ref` for these two. The `key`
  description is shorter.
- A field with an error draws the danger ring on `NumberInput`, `Select`, `Combobox` and
  `DatePicker` too, also as opener buttons in a contained pane.
- A field or an action no longer stores a text longer than the text limit (16 KB): the text
  is cut to the limit and a `limit-text` warning says so. A text field shows at most the
  limit.

### Fixed

- A press on a `Button` no longer clears the text selection.
- A link pressed in one paragraph is followed when another paragraph with links is on the
  view; before, the other paragraph's release let it go. A link in a clickable table row no
  longer clicks the row as well.
- A `SegmentedControl` whose value is none of its options no longer draws its first option
  as chosen.

## 1.0.0-rc.5 (2026-12-09)

The fifth release candidate. For hosts, forms now do the full round trip: a `Form`'s
`onSubmit` gets the fields' values as `event`, so `call("invite", event)` sends the form,
and while that request waits the form takes no other submit and its submit buttons are
busy. Fields check a `pattern`, speak the view's own `messages`, show a broken rule once
the reader leaves a changed text field, and a stopped submit puts the focus in the first
wrong field. Besides that, this release keeps state through a frame cut by its budget,
keeps the IDs of siblings that only moved, merges state edits at every depth, binds loop
rows by key, and tightens timers, requests, comments, headings, selection and charts. The
host API of 1.0.0-rc.4 is kept and added to; one result a host may match on changed (below).

### Breaking

- A `query` or `call` whose answer at once (`Reply::Now`) cannot be stored now gives
  `Effect::Host { ok: false, message }` instead of `Effect::Error`. Host code that matches
  `Effect::Error` to find such failures should match the failed `Effect::Host` instead.
  Before: `Effect::Error("query: <why>")` (or `"call: <why>"`). After:
  `Effect::Host { request: "query NAME", ok: false, message: Some("<why>") }` (or
  `"call NAME"`); the message no longer starts with the action's name, and
  `request.NAME.error` holds it too.

### Added

- `pattern` on `TextField` and `TextArea` (`digits`, `letters`, `alphanumeric`, `slug`,
  `phone`), checked by a `Form` in one pass over the text; `views_runtime::PATTERNS`,
  `pattern_holds` and `pattern_text`.
- `messages` on every form field: the view's own words for a rule; `Runtime::field_line`.
- A `Form`'s `onSubmit` gets the fields' values as `event` (`Runtime::form_values`).
- `Runtime::form_pending`: while a request a form's submit started waits, the form takes
  no submit and its submit buttons are busy and disabled.
- `resetShared` on `Form`: a reset also puts fields bound to shared state back.
- A text field, text area or number field changed and left shows its broken rule before
  any submit; a stopped submit puts the focus in the first wrong field
  (`Runtime::form_first_problem`).
- A frame cut by its budget gives a `limit` warning on the first node it did not draw.
- `cargo xtask deps` fails when a package other than `ui` names the component library or the
  framework in code or in a manifest.
- A `NumberInput` or `Slider` whose computed `min` is above its `max` gives a `bad-value`
  warning naming both while it is drawn.
- `shadowed-name` also warns on a lambda parameter named like a scope or `event`; the hint
  of an `unknown-name` offers the lambda parameters and loop names in scope and, in an
  action, `event`.
- `shadowed-name`: a warning on a loop whose `as` or `index` is named like a scope or `event`.
- The validator warns (`bad-value`) when a constant `Timer every` never runs (no number, 0 or
  below) or is below the least period of 0.1 seconds.
- `views_playground::Clock` (`system()`, `manual(..)`) and `Playground::with_clock`, so the
  playground can run on a clock a test moves with `Playground::advance`; `Playground` also
  gains `time`, `pane`, `editor_text`, `diagnostic_lines`, `replaying`, `open_example`,
  `load` and `start_replay`, and `views_playground::Replay` is the replay's pace.
- `cargo xtask guide --check`, and `docs/generated.sha256`: the digests of the generated
  guide, schema and icon list. The required checks compare them in a test of the xtask
  crate.

### Changed

- The span of an element or an expression covers a comment that follows it directly.
- The to-do example loops over its stored list and filters with an `If`, so its checkboxes
  write under every filter.
- The component library pin moves forward. Every form control carries its `label` as the
  accessible name of its own node, with the control's role: a `RadioGroup`, `Rating`,
  `DatePicker` and `CodeInput` are named directly instead of through a group around them.
- A request that starts or ends computes again only the bindings that read its name in the
  `request` scope, and only when what they read changed.
- `cargo xtask report` is part of the required checks. It exits non-zero when a view has an
  error, draws nothing or streams in to a different view; under CI it reuses the
  screenshots' debug build.
- The generated schema is written with its keys in order.
- A constant `Heading level` that is not 1, 2, 3 or 4 is `bad-value`; the schema allows only
  those four as a literal. `views_catalog::heading_level` gives the level a value draws at.

### Fixed

- A frame cut by its budget keeps the state of the loop rows it skipped, so typed text in a
  row past the cut is not lost.
- `SegmentedControl disabled` takes no press and no key, and draws its segments disabled.
- A comment directly between two expressions or two inline tags no longer reads as a space.
- Siblings that only moved (a swap across a fixed sibling, a reversal, any reorder) keep their
  IDs and arrive as moves, instead of having their content rewritten or being removed and
  inserted again.
- A formula that stops early (`{local.n +}`) in a node that has finished arriving is an
  `expr-syntax` error instead of a blank held back for good.
- `ViewPane::diagnostics` lists a formula that does not parse once, not once from the
  validator and once from the runtime.
- A link in a sentence is drawn lighter under the pointer and lighter still pressed also where
  the theme's link colour is the text colour.
- The pointer is the text cursor over the boxes of a `CodeInput`, as over other text fields;
  a disabled one keeps the arrow.
- Text with `lines` under the `truncate` class (its own or a container's) is cut after its one
  line, so the ellipsis is in view and a selection holds only the drawn words.
- A `Heading` with a computed level below 1 draws as level 1, not as the smallest; a value that
  is no number draws as level 2.
- `Markdown` in a `select-none` subtree is no longer selected or copied.
- An edit adds new starting fields inside records the state already holds, in `local` and
  `shared`, and keeps every value held, null included.
- A write through a loop item in a keyed list finds its row by key, so it lands on the row the
  reader saw after rows were added, removed or moved; a row that is gone refuses the write.
- A write inside one row of a stored list re-evaluates that row only, and a write of the value
  already held re-evaluates nothing and does not raise the store's version.
- The validator reports `bad-bind` for binds to a loop index, to items of a computed list and
  to a whole scope, which the runtime refuses.
- An answer at once that cannot be stored fails its request with
  `Effect::Host { ok: false, message }` (was `Effect::Error`) and `request.NAME.error`, as a
  later answer does.
- The `request` scope follows the newest request of each name: an older `query` of a name
  that ends no longer clears `pending` while a newer `call` of that name waits.
- A `Timer` hidden between two frames, by its branch or by its row leaving a `For`, no
  longer runs once more in the next frame.
- Timers due in the same frame run in document order, `For` rows in list order.

## 1.0.0-rc.4 and earlier

The sections for 1.0.0-rc.4 and 1.0.0-rc.3 are in
[docs/changelog-1.0.0-rc.4.md](docs/changelog-1.0.0-rc.4.md); those for 1.0.0-rc.2,
1.0.0-rc.1 and the work before them are in
[docs/changelog-1.0.0-rc.2.md](docs/changelog-1.0.0-rc.2.md).
