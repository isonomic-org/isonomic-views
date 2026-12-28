# Changelog: 1.1.0

The section of [CHANGELOG.md](../CHANGELOG.md) for 1.1.0, moved here to keep that file
under the size limit.

## 1.1.0 (2026-12-26)

- The manifests in the `v1.1.0` tag (c4d99b7) still say version 1.0.0; they say 1.1.0 on main
  after it.
- `ui` takes the library at `f086d9a`, and Views patches in the library's copy of the framework
  from the same commit, so right-to-left paragraphs wrap in reading order. A patch does not
  carry over to an app: each app adds the same `[patch.crates-io]` stanza itself, or the path
  form when it builds the library from its own checkout (`docs/integration.md`). Without it the
  app still builds, with right-to-left paragraphs wrapped in drawn order.
- The catalog's conversation tier (`docs/spec/catalog-tiers.md`): `StepTrail`,
  `RecommendationCard` and `ResultCarousel` for views written in a conversation, drawn with the
  library's extra components (`ui::extra`). No tier admits a gate. New: `Tier`, `Host::tier`,
  `FixtureHost::in_tier`, `admits`, `added`, `GATES`, `is_gate`, `check_in`, `validate_in`,
  `validate_complete_in`, `validate_artifact_in`, `authoring_guide_in`, `tier_guide`, and the
  codes `gate-component`, `outside-tier` and `view-action`.
- View actions: `actions` on `<View>`, `view_actions` and `ViewAction`; `ConversationHost`,
  `Conversation` and `SentAction` in `views-artifacts` forward a declared action from a press of
  the reader. `Request::act` and `Act` carry the reader's act. `ViewTools` checks views in the
  conversation tier (`with_tier` for another).
- `ui` takes the library at `831eac8` and `isonomic-ui-extra` from the same commit; an app that
  patches the library to its own checkout patches `isonomic-ui-extra` too.

- `ui` names the component library by its new address,
  `https://github.com/isonomic-org/isonomic-ui-kit` (the crate is still `isonomic-ui`), at
  `ef4cf32`. An app that patches the library to its own checkout patches the new address; if
  any of its crates still names the former address, it patches that one too, with the same
  path (`docs/integration.md`).
