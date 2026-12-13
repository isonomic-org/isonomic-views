# Security

## Reporting a vulnerability

Report a security problem in isonomic-views privately, through GitHub's private
vulnerability reporting: open this repository's **Security** tab and choose
**Report a vulnerability**. That opens a private advisory that only the
maintainers can read.

Please do not open a public issue, pull request or discussion for a security
problem, and do not disclose it publicly until a fix has been released.

## What a view cannot do

A view is untrusted text, usually written by a model, so the engine treats it as hostile:

- **No script.** A view is markup and formulas from a fixed catalog. There is no script
  tag and no `eval`; a formula calls only built-in functions and runs within a step
  budget, and parsing never fails or recurses without bound
  (`crates/views-markup/tests/markup.rs`, `crates/views-expr/tests/chains.rs`,
  `crates/views-runtime/tests/runtime.rs`).
- **Nothing outside without the `Host`.** A view has no network, files, processes, data
  or images of its own. Everything it needs goes through the `Host` trait, and every
  method of it denies by default (`crates/views-runtime/tests/runtime.rs`,
  `the_default_host_denies_everything`). The headless crates cannot even name the network,
  files or processes: `cargo xtask deps` checks their source and their dependencies.
- **No address of its own.** An image is an asset name the host resolves; a name that is a
  URL, a data URL or a path is refused before the host is asked
  (`crates/views-runtime/tests/image.rs`).
- **No look of its own.** Colours, sizes and durations are design tokens and classes from
  an allow-list; a raw colour is refused (`crates/views-catalog/tests/colors_codes.rs`).
- **No action by itself.** A list of actions the reader did not start (`onLoad`, a timer)
  may not `call` the host or `open` anything without a question the reader agrees to
  (`crates/views-runtime/tests/load.rs`).
- **Bounded size.** Nodes, depth, source, text, list items, waiting requests, timers and
  notices all have limits; a stream past the source limit is not kept
  (`crates/views-ir/tests/source_limit.rs`).
- **No flood by itself.** Lists nobody pressed show at most 12 notices and start at most 60
  queries a minute; one list shows at most 3 notices and one question is open at a time.
  Arguments and `open` targets reach the host whole, so it sees what would leave. A link
  whose text names another site than it opens is a validator warning
  (`crates/views-runtime/tests/hostile.rs`, `crates/views-catalog/tests/link_text.rs`).

## What a host must do

The engine cannot see the reader's screen or the world outside, so a host that grants a
view anything must:

- Show the real target before it follows an `open`, and never follow one it would not let
  the reader type in.
- Show which view asks when it shows a notice, a question or a dialog, so a view cannot
  pass for the host.
- Grant data, queries and calls by name, to the views that need them, and treat every
  argument a view sends as untrusted input.
- Limit the rate of requests, notices and questions per view as it needs: the engine bounds
  them per action list, at once, and per minute only for lists nobody pressed.
- Never hand a view a token, password or other secret as data: anything a view can read it
  can show.

## What to include

- What the problem is and what an attacker could do with it.
- The version, commit or build you tested.
- Steps to reproduce it, or a proof of concept.

## What to expect

We acknowledge a report within five working days, keep you informed while we
investigate, and credit you in the advisory if you want to be named.
