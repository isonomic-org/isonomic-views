# Renderer: what stays behind the host

Part of the [renderer](renderer.md) spec. The pane opens nothing and fetches nothing on its own:
every link it follows and every picture it draws goes through `Host`, which denies by default.

## Links

A press on a `Link` with `to` and no `onClick`, and a press on a link inside a `Markdown` body,
open the target through `Host::open`, exactly as the action `open(target)` does
(`Runtime::open_link`), and through nothing else: the pane never hands a link to the system.
The app hears the attempt as `ViewEvent::Acted` with `Effect::Host { request: "open <target>",
.. }`; a refusal leaves the same `action` warning on the node that a refused `open` action
leaves, until the next press. A link follows on the primary or middle button, a key or a tap;
another button does nothing.

## Pictures in Markdown

A picture in a `Markdown` body (`![alt](name)`, a reference picture `![alt][ref]` or an HTML
`<img src alt>` in text an expression gives) is an asset name, asked of `Host::image` as an
`Image asset` is (`Runtime::text_images`): once per name, a URL or a path is refused without
reaching the host (`url-not-allowed`), and a refusal or failure is `host-denied`. The first
refusal in a body is the node's warning, with "(and N more images)" when there are more. A
refused picture, or bytes that are not a picture, is drawn as its alt text and is not an image
element; a granted one is drawn from the host's bytes. The text view's image source is the
pane's: a picture it was not given fails at once and is never loaded from its address. `shown`
gives the body as drawn, with refused pictures written as their alt text.
