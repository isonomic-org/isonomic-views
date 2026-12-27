# Catalog tiers, agent components and view actions (views-catalog, views-artifacts)

## Tiers

The catalog has two tiers. A host says which one a view is drawn in with `Host::tier`
(`views_runtime::Tier`); the default is the base tier.

| Tier | Admits | Who uses it |
| --- | --- | --- |
| `Base` | Every component of [catalog.md](catalog.md) | Any host |
| `Conversation` | The base catalog and the agent components below, and `actions` on `<View>` | A host that shows a view a model wrote in a conversation |

- `views_catalog::admits(tier, tag)` and `added(tier)` say what a tier admits and adds.
  `component(tag)` finds a component in any tier, so its props are checked the same way.
- `check_in`, `validate_in`, `validate_complete_in` and `validate_artifact_in` check against a
  tier. The functions without `_in` check against the base tier, where an agent component, or
  `actions` on `<View>`, is an `outside-tier` error.
- `ViewPane` validates and draws in its host's tier. In the base tier an agent component is
  drawn as an unknown tag.
- `ViewTools` (the `view_create` and `view_update` tools) checks views against the
  conversation tier unless made `with_tier`.
- `authoring_guide_in(examples, tier)` is the guide with a section for what the tier adds, after
  the other components. `tier_guide(tier)` is that section alone, for a host that gives the
  short guide. The base guide does not change.

## No gate in any tier

A gate is a component that approves, permits or confirms on a person's behalf. Consent is the
app's, and a view must not be able to look like one. No tier admits:

- the gate components of the component library: `ApprovalCard`, `ApprovalStack`,
  `ConfirmationCard`, `PermissionPrompt` and `TypedConfirmDialog` (`views_catalog::GATES`);
- any tag that speaks of approval, permission or consent (`is_gate`).

Such a tag is a `gate-component` error, with a hint, and not `unknown-component`. An action
whose name speaks of them is refused too (see below). No agent component is given a way to
approve or decline: a step of a `StepTrail` has no waiting state.

## Agent components

All four are display components with no children, drawn with the library's extra components
(`ui::extra`). While a component's source is still arriving it is drawn in its writing state, at
the size its text will give it, and nothing in it can be pressed.

| Tag | Required | Other props | Events (`event` is the item) |
| --- | --- | --- | --- |
| `StepTrail` | `steps`: records `{title, state: done\|running\|pending\|failed, status}`, or texts | `title` | none |
| `RecommendationCard` | `options`: records `{label, reason, confidence: low\|medium\|high}`, the recommended one first | `title` | `onAccept`, `onUndo` |
| `ResultCarousel` | `title`; `items`: records `{title, meta, price, rating, badge, action}` | `subtitle`, `compact` | `onAction` (the card's button, shown with it), `onOpen` (the title) |
| `FollowUps` | `items`: texts, or records `{title, prompt}` | `title` | `onSelect` (`event` is the text to send: `prompt`, else `title`) |

`FollowUps` shows at most 6 chips, in a row that wraps; an item with a blank title is left out. Outside the conversation tier it is drawn as nothing, since there is no one to send to, and the validator says `outside-tier`. A state the trail does not know draws as pending. A rating is clamped to 0 to 5. Lists keep to the
list limit. A step runs no timer.

## View actions

A view in the conversation tier may declare what it sends back, on its root:

```
<View version="0.1" actions={[
  {name: "book", label: "Book this flight", values: {flight: "text", seats: "number"}}
]}>
  <Button onClick={call("book", {flight: local.picked, seats: 2})}>Book</Button>
</View>
```

- `name`: lower case letters, digits and `_`, starting with a letter, at most 32 characters,
  unique in the view, and not speaking of approval, permission or consent.
- `label`: the sentence the reader's message shows, as if they had typed it; one line, at most
  80 characters.
- `values`: at most 8, each `text`, `number` or `boolean`; may be left out.
- At most 8 actions. The list is written out in full: it may not read state or data.

A fault is one `view-action` error on the root, and the view then declares nothing.
`views_catalog::view_actions(doc)` reads a sound declaration.

## The conversation host

`views_artifacts::ConversationHost` is the host for one view of a conversation. It says the
conversation tier, keeps every popup inside the pane (`contain_overlays` is always true), and
sends a declared action to the app's `Conversation` as a `SentAction`: the view's id and
version, the action, its values as a JSON object, the label, and the reader's act. Everything
else goes to the host it wraps (`with_host`), which denies by default; a declared name shadows
a function of the same name.

A declared `call` is sent only when all of these hold, and is otherwise refused (the view sees a
failed request):

- It comes from a press of the reader: `Request::act` is set and its prop is one of `PRESSES`
  (`onClick`, `onSubmit`, `onRowClick`, `onAccept`, `onAction`, `onOpen`). The view acting by
  itself (on load, from a timer), a hover, a focus, a key, a change of a field, and anything
  that runs after waiting for a late answer is not one. The reader's answer to a question is
  a press of its own, through the prop of the list that asked.
- It is the first action of that press: one press sends one action.
- Its values are a record of declared names only, each of its declared kind (a text at most
  1,000 characters); a null value is left out.

The app is handling the press while `Conversation::send` runs, so it attaches the reader's
action token to the message there. It may refuse; the refusal is the view's error and the next
press tries again. After `view_update` the app calls `show` with the new version, whose
declaration then applies.

`Request::act` (`views_runtime::Act`) carries a serial number, the same for every request one
act makes, and the event prop. `Runtime::dispatch` and `Runtime::answer` start an act; a hover,
the view's own lists and what follows `Runtime::settle` carry none.
