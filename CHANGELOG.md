# Changelog

All notable changes to Isonomic Views. Versions follow semantic versioning; every crate in the
workspace shares one version.

## Unreleased

### Added

- `SharedStore::subscribe` and `unsubscribe` (defaults that do nothing, so existing stores
  compile unchanged), `Change`, `Listener` and `ListenerId`: a store tells its viewers of each
  change, and `ViewPane` redraws on it without polling. `MemoryStore` tells its listeners.
  `Runtime::watch_shared` and `unwatch_shared`.
- `SyncedStore`, `Write`, `WriteKind` and `Stamp`: a copy of `shared` kept in step with
  copies in other processes through the host, with conflict rules for writes that cross
  (`docs/spec/runtime-shared.md`).
- `views-artifacts`, a new headless crate: the `view_create` and `view_update` tools a model
  calls (`ViewTools`, with closed and bounded input schemas from `ViewTools::specs`), the
  contract's result object (`ToolResult`), and the versioned store behind them
  (`ArtifactStore`, with `MemoryStore` in memory). A conversation holds at most 16 views and 50
  versions of each by default (`Caps`).
- `TextField type="url"` and `type="tel"`: a web address and a phone number field, which tell
  the platform's autofill and assistive technology what they hold.

### Changed

- README, "Stability": a component's accepted children, props and prop values may widen in a
  minor release, never narrow.

### Fixed

- A request the host answers `Reply::Later` while `MAX_WAITING` others are waiting, which fails
  at once, is now told to the host through `Host::cancel(ticket)`, as a cancelled or timed-out
  request is, so the host no longer keeps a ticket nothing will settle.

## 1.0.0-rc.6 (2026-12-10)

The sixth release candidate. For hosts, the headline is the public API made safe to grow: enums
that may gain a variant and structs that may gain a field are `#[non_exhaustive]`, structs a
host builds get constructors and `with_*` setters, and hooks for tests are hidden (README,
"Stability"). Code that matched or built these must change once, as shown below; after that, a
new variant, field, prop or diagnostic is a minor change. Besides that, the view pane hands the
runtime each change as patches, so a streamed chunk costs what it changed; inline tags work in
callouts, list items, table columns, card titles and stat labels; tables filter, take keys and
show totals under a header that stays; tooltips, dialogs, popovers and menus follow the
keyboard; capped containers scroll; links in a sentence take the focus; table rows copy with
tabs; and select all selects the view's text.

### Breaking

- `views_catalog::Children` has a new variant `Styled` and is now `#[non_exhaustive]`, so later
  policies do not break a host: a `match` over it outside the catalog needs a `_` arm.
  Before: `enum Children { None, Text, Inline, Any, Only(..) }`, matched exhaustively; after:
  `#[non_exhaustive] enum Children { None, Text, Inline, Styled, Any, Only(..) }`, matched with
  a `_ => ..` arm. `Badge` and `Button` children are `Styled` (were `Text`), `Callout` is
  `Inline` (was `Text`), `List` is `Inline` (was `None`), `Stat` is `Only(["Chart", "Label"])`
  (was `Only(["Chart"])`).
- `style::callout_accent(t)` is replaced by `style::callout_colors(t, tone)`, which gives the
  text, fill and border of every tone; a tone it does not know gives the page's foreground,
  background and border. Before: `let (text, fill, border) = style::callout_accent(t);`;
  after: `let (text, fill, border) = style::callout_colors(t, "accent");`.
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
  `NodeData::new`, `Request::new` and `SlotRequest::new` are new. A `Run` is no longer built
  to compare with one. Before: `assert_eq!(run, Run { text, style: RunStyle::default() })`;
  after: `assert_eq!((run.text, run.style), (text, RunStyle::default()))`.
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

## 1.0.0-rc.5 and earlier

The section for 1.0.0-rc.5 is in [docs/changelog-1.0.0-rc.5.md](docs/changelog-1.0.0-rc.5.md);
those for 1.0.0-rc.4 and 1.0.0-rc.3 are in
[docs/changelog-1.0.0-rc.4.md](docs/changelog-1.0.0-rc.4.md); those for 1.0.0-rc.2,
1.0.0-rc.1 and the work before them are in
[docs/changelog-1.0.0-rc.2.md](docs/changelog-1.0.0-rc.2.md).
