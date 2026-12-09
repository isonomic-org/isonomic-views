// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `pattern` on a text field: the shape its text must have, a name from a fixed list. Each
//! shape is checked in one pass over the text, so no text, however long, makes a check slow,
//! and there is no expression an author could write that backtracks.

/// The shapes `pattern` names.
pub const PATTERNS: [&str; 5] = ["digits", "letters", "alphanumeric", "slug", "phone"];

/// The fewest and the most digits a phone number has.
const PHONE_DIGITS: std::ops::RangeInclusive<usize> = 7..=15;

/// Whether `text` has the shape `name`. A name not in [`PATTERNS`] asks for nothing.
pub fn pattern_holds(name: &str, text: &str) -> bool {
    match name {
        "digits" => text.chars().all(|c| c.is_ascii_digit()),
        "letters" => text.chars().all(char::is_alphabetic),
        "alphanumeric" => text.chars().all(char::is_alphanumeric),
        "slug" => slug(text),
        "phone" => phone(text),
        _ => true,
    }
}

/// The line a field shows when its text does not have the shape `name`.
pub fn pattern_text(name: &str) -> &'static str {
    match name {
        "digits" => "Use digits only.",
        "letters" => "Use letters only.",
        "alphanumeric" => "Use letters and digits only.",
        "slug" => "Use lowercase letters, digits and single dashes between them.",
        "phone" => "Enter a phone number.",
        _ => "Use the form asked for.",
    }
}

/// Lowercase letters and digits in runs joined by single dashes: `my-page-2`.
fn slug(text: &str) -> bool {
    let mut after_dash = true;
    for b in text.bytes() {
        match b {
            b'a'..=b'z' | b'0'..=b'9' => after_dash = false,
            b'-' if !after_dash => after_dash = true,
            _ => return false,
        }
    }
    !after_dash
}

/// Seven to fifteen digits, perhaps after a `+`, with spaces, dashes, dots and brackets
/// between them: `+1 (555) 010-9999`.
fn phone(text: &str) -> bool {
    let text = text.strip_prefix('+').unwrap_or(text);
    let mut digits = 0;
    for c in text.chars() {
        match c {
            '0'..='9' => digits += 1,
            ' ' | '-' | '.' | '(' | ')' => {}
            _ => return false,
        }
    }
    PHONE_DIGITS.contains(&digits)
}
