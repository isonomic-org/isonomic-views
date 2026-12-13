// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `<Kbd>`: a shortcut written as text, read into keystrokes and keys.
//!
//! Keystrokes are separated by spaces and the keys of one keystroke by `-` or `+`, with
//! spaces around a separator ignored (`Ctrl + K` is `ctrl+k`). A `-` or `+` where a key is
//! expected is that key: `ctrl--` is control and minus, `-` alone is minus.

/// The keystrokes of a shortcut, each a list of its keys as written.
pub(crate) fn strokes(text: &str) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut stroke: Vec<String> = Vec::new();
    let mut word = String::new();
    // The separator just read, while the key after it has not come yet.
    let mut pending: Option<char> = None;
    let mut spaced = false;
    for c in text.chars() {
        if c.is_whitespace() {
            if !word.is_empty() {
                stroke.push(std::mem::take(&mut word));
            }
            spaced = true;
            continue;
        }
        if (c == '-' || c == '+') && word.is_empty() && (stroke.is_empty() || pending.is_some()) {
            // A key, not a separator.
            if pending.is_none() && spaced && !stroke.is_empty() {
                out.push(std::mem::take(&mut stroke));
            }
            stroke.push(c.to_string());
            pending = None;
        } else if c == '-' || c == '+' {
            if !word.is_empty() {
                stroke.push(std::mem::take(&mut word));
            }
            pending = Some(c);
        } else {
            if word.is_empty() && pending.is_none() && spaced && !stroke.is_empty() {
                out.push(std::mem::take(&mut stroke));
            }
            pending = None;
            word.push(c);
        }
        spaced = false;
    }
    if !word.is_empty() {
        stroke.push(word);
    }
    // A separator at the very end is the key itself: `ctrl-` is control and minus.
    if let Some(c) = pending {
        stroke.push(c.to_string());
    }
    if !stroke.is_empty() {
        out.push(stroke);
    }
    out
}

/// What a key's cap shows: a symbol for a modifier or a key that has one, a letter in
/// capitals, any other name with a capital first letter.
pub(crate) fn cap(key: &str) -> String {
    let symbol = match key.to_lowercase().as_str() {
        "cmd" | "command" | "meta" | "super" => "⌘",
        "shift" => "⇧",
        "alt" | "option" | "opt" => "⌥",
        "ctrl" | "control" => "⌃",
        "enter" | "return" => "↵",
        "backspace" => "⌫",
        "delete" | "del" => "⌦",
        "escape" | "esc" => "esc",
        "tab" => "⇥",
        "left" => "←",
        "right" => "→",
        "up" => "↑",
        "down" => "↓",
        _ => return capital(key),
    };
    symbol.to_string()
}

/// The words a screen reader says for a key.
fn word(key: &str) -> String {
    let w = match key.to_lowercase().as_str() {
        "cmd" | "command" | "meta" => "Command",
        "super" => "Super",
        "alt" => "Alt",
        "option" | "opt" => "Option",
        "ctrl" | "control" => "Control",
        "return" => "Return",
        "esc" | "escape" => "Escape",
        "del" | "delete" => "Delete",
        "pageup" => "Page Up",
        "pagedown" => "Page Down",
        "-" => "Minus",
        "+" => "Plus",
        "=" => "Equals",
        "," => "Comma",
        "." => "Period",
        "/" => "Slash",
        _ => return capital(key),
    };
    w.to_string()
}

fn capital(key: &str) -> String {
    let mut chars = key.chars();
    match chars.next() {
        Some(first) if chars.clone().next().is_none() => first.to_uppercase().collect(),
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The whole shortcut in words, as a screen reader says it: "Control Shift P", and two
/// keystrokes as "Command K, Command S".
pub(crate) fn spoken(strokes: &[Vec<String>]) -> String {
    strokes
        .iter()
        .map(|s| s.iter().map(|k| word(k)).collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(t: &str) -> Vec<Vec<String>> {
        strokes(t)
    }

    fn want(s: &[&[&str]]) -> Vec<Vec<String>> {
        s.iter()
            .map(|k| k.iter().map(|k| k.to_string()).collect())
            .collect()
    }

    #[test]
    fn separators_minus_and_sequences() {
        assert_eq!(keys("cmd-k"), want(&[&["cmd", "k"]]));
        assert_eq!(keys("Ctrl + K"), want(&[&["Ctrl", "K"]]));
        assert_eq!(keys("ctrl--"), want(&[&["ctrl", "-"]]));
        assert_eq!(keys("ctrl-+"), want(&[&["ctrl", "+"]]));
        assert_eq!(keys("ctrl-"), want(&[&["ctrl", "-"]]));
        assert_eq!(keys("-"), want(&[&["-"]]));
        assert_eq!(keys("cmd-k cmd-s"), want(&[&["cmd", "k"], &["cmd", "s"]]));
        assert_eq!(keys("g g"), want(&[&["g"], &["g"]]));
        assert!(keys("").is_empty());
        assert!(keys("  ").is_empty());
    }

    #[test]
    fn caps_and_words() {
        assert_eq!(cap("Backspace"), "⌫");
        assert_eq!(cap("k"), "K");
        assert_eq!(cap("pagedown"), "Pagedown");
        assert_eq!(cap("é"), "É");
        assert_eq!(spoken(&strokes("ctrl-shift-p")), "Control Shift P");
        assert_eq!(spoken(&strokes("cmd-k cmd-s")), "Command K, Command S");
        assert_eq!(spoken(&strokes("ctrl--")), "Control Minus");
    }

    #[test]
    fn odd_text_never_panics() {
        for t in ["--", "++", "+-+", " - ", "a--b", "😀-é", "\t+\t", "-a -b"] {
            let s = strokes(t);
            assert!(
                s.iter()
                    .all(|k| !k.is_empty() && k.iter().all(|k| !k.is_empty()))
            );
        }
    }
}
