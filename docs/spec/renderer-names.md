# Renderer: the names icons and slots are read by

Part of the [renderer](renderer.md) spec. An icon and a slot draw no words of their own; their
`label` is the name assistive technology reads for them.

## Icon label

`<Icon label="...">` is the icon's accessible name and is never drawn. A labelled icon is an
image (`Role::Image`) named by the label, trimmed; an icon without a label, or with one that is
empty or only spaces, is decorative and is not in the accessibility tree. The label may be an
expression and follows it each frame. The name adds nothing to the layout: a labelled icon takes
exactly the space of its size. A word shown on hover is a `Tooltip` around the icon. The catalog
documents the prop as the name read out, so an author does not expect a caption (`icon.rs`).

## Icon names from an expression

A literal `name` outside the icon set is a `bad-value` error from the validator. A name an
expression gives is checked each frame by the renderer (`Runtime::checked_text`): when its text
is not a catalog icon the icon draws `square`, in its size and color, and the node has a
`bad-value` warning whose hint is the validator's (`views_catalog::icon_hint`: up to four near
names, `trash-2` offers `trash-can`). A null value draws `square` with no warning, as the value
may not be known yet; a number is checked as its text. The warning is replaced as the value
changes and goes when the name is an icon again. Inside a `For` each instance has its own, which
goes when that instance is no longer drawn (`keep_text_images`).

## Slot label

`<Slot label="...">` names the slot's content. Granted or denied, the slot sits in a group
(`Role::Group`) named by the label, trimmed, so a screen reader names the content before the host's
own; with no label, or an empty one, there is no group. A granted slot never draws the label: the
host draws a heading if it wants one. A denied slot's notice names it, "Meeting notes is not
available here.", or is the fixed sentence "This content is not available here." without a label;
the notice is plain text, never parsed, wraps in the slot's width, and is what `ViewPane::shown`
gives for the slot. A bound label follows its expression each frame.
