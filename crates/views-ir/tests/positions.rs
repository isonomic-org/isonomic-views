// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Line and column of a diagnostic: 1-based, columns in characters, right for CR LF and for
//! multi-byte text, and never a panic for an offset out of range.

use views_ir::{Diagnostic, Position, Severity, Span, position};

fn at(line: usize, column: usize) -> Position {
    Position { line, column }
}

#[test]
fn the_first_character_is_line_one_column_one() {
    assert_eq!(position("", 0), at(1, 1));
    assert_eq!(position("abc", 0), at(1, 1));
    assert_eq!(position("abc", 2), at(1, 3));
    assert_eq!(position("abc", 3), at(1, 4));
}

#[test]
fn each_kind_of_line_break_counts_once() {
    for src in ["ab\ncd\nef", "ab\r\ncd\r\nef", "ab\rcd\ref", "ab\r\ncd\nef"] {
        let e = src.find('e').unwrap();
        assert_eq!(position(src, e), at(3, 1), "{src:?}");
        assert_eq!(position(src, e + 1), at(3, 2), "{src:?}");
        let c = src.find('c').unwrap();
        assert_eq!(position(src, c), at(2, 1), "{src:?}");
    }
}

#[test]
fn the_middle_of_a_cr_lf_is_its_start() {
    let src = "ab\r\ncd";
    assert_eq!(position(src, 2), at(1, 3));
    assert_eq!(position(src, 3), at(1, 3));
    assert_eq!(position(src, 4), at(2, 1));
}

#[test]
fn columns_count_characters_not_bytes() {
    let src = "é😀x\n中文y";
    assert_eq!(position(src, src.find('x').unwrap()), at(1, 3));
    assert_eq!(position(src, src.find('y').unwrap()), at(2, 3));
}

#[test]
fn an_offset_inside_a_character_or_past_the_end_is_clamped() {
    let src = "a😀b";
    // Bytes 2, 3 and 4 are inside the emoji, which starts at byte 1.
    for inside in 2..5 {
        assert_eq!(position(src, inside), at(1, 2), "{inside}");
    }
    assert_eq!(position(src, src.len()), at(1, 4));
    assert_eq!(position(src, usize::MAX), at(1, 4));
    assert_eq!(position("a\n", 99), at(2, 1));
}

#[test]
fn a_diagnostic_gives_its_start_and_end() {
    let src = "<View version=\"0.1\">\r\n<Text>é😀</Text>\r\n<Frobnicate />\r\n</View>";
    let start = src.find("<Frobnicate").unwrap();
    let d = Diagnostic::new("unknown-component", Severity::Error, "x").at(Span {
        start,
        end: start + "<Frobnicate />".len(),
    });
    assert_eq!(d.position(src), Some(at(3, 1)));
    assert_eq!(d.end_position(src), Some(at(3, 15)));
    let none = Diagnostic::new("empty", Severity::Error, "x");
    assert_eq!(none.position(src), None);
    assert_eq!(none.end_position(src), None);
}

#[test]
fn every_offset_of_a_mixed_text_has_a_position_in_order() {
    let src = "a\r\nб😀\rc\n\nд";
    let mut last = at(1, 1);
    for i in 0..=src.len() + 2 {
        let p = position(src, i);
        assert!(p >= last, "{i}: {p:?} before {last:?}");
        assert!(p.line >= 1 && p.column >= 1);
        last = p;
    }
    assert_eq!(last, at(5, 2));
}
