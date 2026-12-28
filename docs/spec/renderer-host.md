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

A picture in a `Markdown` body (`![alt](name)` or a reference picture `![alt][ref]`) is an asset
name, asked of `Host::image` as an `Image asset`
is (`Runtime::text_images`): once per name, a URL or a path is refused without reaching the host
(`url-not-allowed`), and a refusal or failure is `host-denied`. The first refusal in a body is the
node's warning, with "(and N more images)" when there are more; each instance of a body inside a
`For` has its own (`text_images` takes the instance), which goes when that instance is no longer
drawn (`keep_text_images`). A name is a URL or a path when it holds `://` or `\`, starts with `/`,
`./`, `../`, `~/` or `www.`, is a drive letter (`C:/x`) or starts with `data:`, `file:`, `blob:`,
`mailto:`, `http:`, `https:`, `ftp:`, `javascript:`, `about:` or `filesystem:`, in any case.

The body is drawn exactly as written. It is read only to know which names to ask for, as the text
view reads it: math on, and text between two dollar signs that no math renderer claims read again
as prose. HTML in a body is shown as the text it is written as (`renderer-text.md`), so an
`<img>` tag names no picture and nothing in it is asked for, drawn or loaded. A granted picture is
drawn from the host's bytes. The text view's image source is the pane's: a refused picture and
bytes that are not a picture fail at once and are never loaded from an address. A refused picture
is not loaded; refused or whose bytes are no picture, it shows its alt text in muted type where
the picture would be, read out as an image with that name: the pane claims it with a Markdown
extension of the text view, since the text view has no fallback of its own for a picture that
fails. `shown` gives the body as written.
