// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rounding and reading numbers: the rules `round`, `num` and the number formats share.

/// `x` rounded to `digits` decimals, a half away from zero, by the same rule as the number
/// formats, so `round(x, d)` and `number(x, d)` always agree. A finite number stays finite.
pub(crate) fn round_to(x: f64, digits: usize) -> f64 {
    if !x.is_finite() || x.fract() == 0.0 {
        return x;
    }
    let r: f64 = fixed(x.abs(), digits.min(10)).parse().unwrap_or(x.abs());
    r.copysign(x)
}

/// `clamp(x, lo, hi)`: `x` held to `hi`, then to `lo`, so `lo` wins when the range is
/// reversed. A NaN `x` stays NaN; a NaN bound holds nothing.
pub(crate) fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    let x = if x > hi { hi } else { x };
    if x < lo { lo } else { x }
}

/// The number written in `text`: digits with an optional sign, point, exponent and thousands
/// commas. Words the float parser also reads (`NaN`, `inf`, `infinity`) and numbers too large
/// to hold are no number.
pub(crate) fn of_text(text: &str) -> Option<f64> {
    let s = text.trim().replace(',', "");
    let written = s
        .bytes()
        .all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e' | b'E'));
    if !written {
        return None;
    }
    s.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// `abs` (not negative) as decimal text with `decimals` places, a half away from zero. The
/// rounding works on the shortest decimal text that reads back as the number (what Rust's
/// `{}` prints), so `1.45` is a tie that rounds to `1.5` although the stored value is just
/// below `1.45`.
pub(crate) fn fixed(abs: f64, decimals: usize) -> String {
    shifted(abs, 0, decimals)
}

/// [`fixed`] of `abs` times `10^shift`, with the point moved in the text rather than the
/// number multiplied, so `0.285` as a percent is the tie `28.5`, not `28.499999999999996`.
pub(crate) fn shifted(abs: f64, shift: usize, decimals: usize) -> String {
    // The shortest text that reads back as the same number; never in exponent form.
    let shortest = format!("{abs}");
    let point = shortest.find('.').unwrap_or(shortest.len()) + shift;
    let mut digits: Vec<u8> = shortest.bytes().filter(|b| *b != b'.').collect();
    let keep = point + decimals;
    if digits.len() < keep + 1 {
        digits.resize(keep + 1, b'0');
    }
    let up = digits.get(keep).is_some_and(|d| *d >= b'5');
    digits.truncate(keep);
    let mut int_len = point;
    if up {
        let mut i = keep;
        loop {
            if i == 0 {
                digits.insert(0, b'1');
                int_len += 1;
                break;
            }
            i -= 1;
            if digits[i] == b'9' {
                digits[i] = b'0';
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    // Moving the point can leave zeros in front: `0.5` shifted is `050`.
    let lead = digits[..int_len - 1]
        .iter()
        .take_while(|d| **d == b'0')
        .count();
    let mut out = String::from_utf8_lossy(&digits[lead..int_len]).into_owned();
    if decimals > 0 {
        out.push('.');
        out.push_str(&String::from_utf8_lossy(&digits[int_len..]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_rounds_half_away_from_zero() {
        assert_eq!(fixed(2.5, 0), "3");
        assert_eq!(fixed(0.125, 2), "0.13");
        assert_eq!(fixed(0.1, 3), "0.100");
        assert_eq!(fixed(9.995, 2), "10.00");
        assert_eq!(fixed(1.45, 1), "1.5");
        assert_eq!(fixed(3.0, 2), "3.00");
        assert_eq!(fixed(1e-7, 2), "0.00");
        assert_eq!(shifted(0.285, 2, 0), "29");
        assert_eq!(shifted(0.5, 2, 1), "50.0");
        assert_eq!(shifted(0.0001, 2, 2), "0.01");
        assert_eq!(shifted(12.0, 2, 0), "1200");
        assert_eq!(fixed(99.5, 0), "100");
        assert_eq!(fixed(0.0, 2), "0.00");
        assert_eq!(fixed(1e300, 0).len(), 301);
    }

    #[test]
    fn round_keeps_large_numbers() {
        assert_eq!(round_to(1e308, 2), 1e308);
        assert_eq!(round_to(2.5, 0), 3.0);
        assert_eq!(round_to(-0.125, 2), -0.13);
    }

    #[test]
    fn text_must_be_written_as_digits() {
        assert_eq!(of_text(" 1,234.5 "), Some(1234.5));
        assert_eq!(of_text("-2e3"), Some(-2000.0));
        for s in ["NaN", "inf", "-infinity", "1e400", "", "abc"] {
            assert_eq!(of_text(s), None, "{s}");
        }
    }
}
