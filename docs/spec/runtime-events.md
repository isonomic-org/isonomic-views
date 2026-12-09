# Runtime: pointer and keyboard events

Part of the runtime spec ([runtime.md](runtime.md)), kept on its own page for size.

`Runtime::hover(id, frame, inside)` runs `onHover` with `inside` as `event`. The pointer
passing over is no press, so the list stands as `onLoad` does: `call` and `open` need a
`confirm` first. `onFocus` and `onBlur` are dispatched as other events, with the field's value.
The renderer runs none of the three on a `disabled` control.

`Runtime::key(id, frame, name, in_field)` runs the root's `onKey` with the key's name as
`event` when `Runtime::wants_key` says so. A name lists the held modifiers in the order
`ctrl`, `alt`, `shift`, `meta`, then the key, joined by `+` ("ctrl+shift+k", "escape", "?").
A press is named by the key and the modifiers held, never by what Alt (Option, or AltGr,
which some platforms send as Ctrl and Alt) makes the key type: Option and `/` types `÷` and is
"alt+/", AltGr and `8` is "ctrl+alt+8". Only Shift changes the name. Letters are lower case
and a capital is `shift` with its letter ("A" is "shift+a"); any other character with Shift
held is named by the character Shift alone makes it type, without `shift`, whatever else is
held (Shift and `/` is "?", Ctrl, Shift and `/` is "ctrl+?", Option, Shift and `/` is
"alt+?"; "ctrl+/" is Ctrl and `/` alone). The typed character is used for that only when Alt
is not held; when it is, or the platform gives the key unshifted and says nothing of what it
types (no character, or with Ctrl or Meta the key itself), the character is the one Shift
types on that key on the US layout. A key the platform already gives as a character Shift
types there (`?` with Shift held) is that character, so Ctrl, Shift and `?` is "ctrl+?". Any
other key with no such character keeps its own, and with Ctrl or Meta also `shift`, so Ctrl,
Shift and that key is never Ctrl and the key alone.
`parse_key` reads a key as a view writes it, also "Esc", "cmd+Enter" or "ArrowUp", and
`key_name` names a key from what the platform reports, the key and the character it types;
both give None for no key, and `parse_key` for a name no press gets: `shift` with a character
that is no letter ("shift+/"), and `alt` with a character only Option types on the US Mac
layout ("alt+÷"; `option_key` gives the key to write, "alt+/"). With a `keys` list (or one
text) only the keys it names run `onKey`, at most `MAX_KEYS` (32) of them, and only text in
the list names a key. A list from a formula (`keys={local.keys}`) is not checked before it
runs: an entry that is no text or names no key runs on no key, entries after the first 32 are
not read and run on no key, and a value that is neither a list nor text runs on none;
without one every key runs it but one that may type a character (`is_typing`: one character
or space, with no modifier, `shift`, `alt`, or `ctrl` and `alt` together, the last two for
Option and AltGr; `meta`, or `ctrl` without `alt`, makes a chord). A key that may type never
runs it while a field has the focus (`in_field`): a control that takes typed text, listed or
not, so Option and AltGr type in a field. A focused button, checkbox or select takes no
typing, so its keys still run `onKey`. The validator reads one text in braces (`keys={"?"}`) as a list of one.
