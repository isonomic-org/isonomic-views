# Progress

A successor session can resume from this file alone.

## Where things stand (29 November 2026)

Milestones 0 and 1 are merged. The build log, with every deviation, is docs/status.md.

| Step | Issue | State |
| --- | --- | --- |
| Milestone 0 (eight pull requests, #1 to #7 and #11) | | merged |
| Switch `ui` from gpui-kit to isonomic-ui | #12 | merged (#14) |
| Incremental re-parse while streaming | #8 | merged (#15) |
| UI tests on the main thread, shared CI | #18 | merged (#17, #13), closed |
| Licence, public repository, local CI copy | | merged (#20, #21) |
| Shared state pushed to viewers | #9 | on hold until the engine has a shared-state store |

## Open tasks, in order

1. Run the `ci` workflow by hand once to see macOS green, and fix what it finds. One run, not
   repeated: the Actions budget is $40 a month.
2. Move `UI_REF` to current isonomic-ui `main`. By design the work is in
   `crates/views-gpui/src/style.rs`: remap the catalog's icon names to the library's current
   `IconName` set, re-check token names, update `Cargo.lock` with it, render every screenshot
   and look at each one.
3. #23, host slot component: a catalog component whose content the host draws (requested by
   the editor for inline content in blocks defined with views). Catalog, runtime (`Host` gains
   a slot method, denied by default) and renderer (a placeholder the host fills). Link the
   merged pull request on #23.
4. CI cleanup, optional: both repositories are public, so the sibling checkout no longer needs
   the `UI_DEPLOY_KEY` secret. The workflow copy stays identical to the SDK's, so change it
   there first. Deleting the secret or the deploy key is Omar's call.
5. #9 when the engine has a shared-state store.
6. The 2,000-node view draws in 24.2 ms on the software renderer. Measure on a real Mac (the
   test machine is a 2020 Intel MacBook Pro) before optimizing.

## Working rules from Omar

- Merge your own pull requests once every check is green. A change to a shared contract (the
  session event schema once frozen, the SDK wire interface, org-wide CI) gets the label
  `needs-master` and waits for the master session.
- Before each new task, handle open issues labelled `master` first.
- Don't block on Omar. Escalate only purchases, secrets, GitHub re-confirmation and
  irreversible deletions.
- Commit as Omar Qadmiri <omar@isonomic.com>. Commits, pull requests, issues and code carry no
  tool attribution, and no other product, repository or account name.
- One task per branch and pull request; update docs/status.md (newest first) and this file at
  each issue boundary.

## Decisions (do not reopen)

- Isonomic UI is a path dependency on a sibling checkout at the commit in `UI_REF`. Only the
  `ui` crate names it; inside views-gpui only `style.rs` reads the theme or names icons. Move
  `UI_REF` and `Cargo.lock` together.
- `Cargo.lock` is committed and exempt from the 20 KB rule.
- Host and SharedStore: the engine side (grants, persistence, push) belongs to the Desktop
  engine; binding artifacts to the SDK belongs to Chat. Grants are per artifact, start empty,
  are always shown to the user, and are decided and stored by the engine, never by the
  artifact. Keep the fixture host for tests.
- Streaming and a full re-parse give identical maps and patches; the property tests guard it.
- macOS CI runs on manual dispatch only. Licence GPL-3.0-or-later.
- Changes to the contract in docs/artifact-contract.md are agreed with the Chat project first.

## CI

- `.github/workflows/ci.yml` calls this repository's `rust-ci.yml` (kept identical to the
  SDK's) with `ui: true`, which checks isonomic-ui out next to the repository at `UI_REF`,
  plus `linux-gui-libs`, `mesa-vulkan-drivers`, `xtask: deps screenshots` and the screenshots
  as an artifact. Toolchain 1.98.
- Required checks: `rust / fmt, clippy, test (ubuntu-latest)` and `rust / file sizes and
  names`, plus macOS when dispatched.
- The workflow does not pass `--locked`; `cargo xtask` does.

## Environment notes

- Any sandbox with GitHub access can clone both repositories over HTTPS (README).
- Rendering on Linux: `mesa-vulkan-drivers libvulkan-dev libxkbcommon-dev
  libxkbcommon-x11-dev libwayland-dev libxcb1-dev libx11-xcb-dev libasound2-dev
  libfontconfig-dev libfreetype-dev libssl-dev`.
- The GitHub connector can't read check runs or write `.github/workflows/*`, and fails on files
  over about 25 KB; push those with git. Jobs that fail with no steps usually mean an Actions
  billing limit: read the job annotations.
