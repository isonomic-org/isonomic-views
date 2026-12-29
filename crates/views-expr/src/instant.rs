// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Date-times written as text: `2027-03-14T09:30`, with seconds, and with a zone (`Z`,
//! `+02:00`) when they name one moment for every reader.

/// A day, the seconds since its midnight, and the offset from UTC in seconds it was
/// written in, if it names one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stamp {
    pub day: i64,
    pub seconds: u32,
    pub offset: Option<i32>,
}

fn two(b: &[u8], at: usize, most: u32) -> Option<u32> {
    let p = b.get(at..at + 2)?;
    if !p.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let n = u32::from(p[0] - b'0') * 10 + u32::from(p[1] - b'0');
    (n <= most).then_some(n)
}

/// The offset a zone designator writes: `Z`, `+02`, `+0200` or `+02:00`.
fn zone(z: &[u8]) -> Option<i32> {
    let (sign, rest) = match z.first()? {
        b'Z' | b'z' if z.len() == 1 => return Some(0),
        b'+' => (1, &z[1..]),
        b'-' => (-1, &z[1..]),
        _ => return None,
    };
    let h = two(rest, 0, 14)?;
    let m = match rest.len() {
        2 => 0,
        4 => two(rest, 2, 59)?,
        5 if rest[2] == b':' => two(rest, 3, 59)?,
        _ => return None,
    };
    Some(sign * (h * 3600 + m * 60) as i32)
}

/// Read `YYYY-MM-DDTHH:MM`, with `:SS` and a fraction of a second if given, a space for the
/// `T`, and a zone after it.
pub(crate) fn parse(s: &str) -> Option<Stamp> {
    let s = s.trim();
    let b = s.as_bytes();
    let day = crate::date::parse_iso(s.get(..10)?)?;
    if !matches!(b.get(10)?, b'T' | b't' | b' ') {
        return None;
    }
    let h = two(b, 11, 23)?;
    if b.get(13) != Some(&b':') {
        return None;
    }
    let m = two(b, 14, 59)?;
    let mut at = 16;
    let mut sec = 0;
    if b.get(at) == Some(&b':') {
        sec = two(b, at + 1, 59)?;
        at += 3;
        if b.get(at) == Some(&b'.') {
            at += 1;
            let digits = b[at..].iter().take_while(|c| c.is_ascii_digit()).count();
            if digits == 0 {
                return None;
            }
            at += digits;
        }
    }
    let rest = &b[at..];
    let offset = if rest.is_empty() {
        None
    } else {
        Some(zone(rest)?)
    };
    Some(Stamp {
        day,
        seconds: h * 3600 + m * 60 + sec,
        offset,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_times_are_read_with_their_zone() {
        let day = crate::date::parse_iso("2027-03-14").unwrap_or_default();
        let at = |seconds, offset| {
            Some(Stamp {
                day,
                seconds,
                offset,
            })
        };
        assert_eq!(parse("2027-03-14T09:30"), at(34_200, None));
        assert_eq!(parse("2027-03-14 09:30:15"), at(34_215, None));
        assert_eq!(parse("2027-03-14T09:30:15.250Z"), at(34_215, Some(0)));
        assert_eq!(parse("2027-03-14T09:30+02:00"), at(34_200, Some(7200)));
        assert_eq!(parse("2027-03-14T09:30-0530"), at(34_200, Some(-19_800)));
        assert_eq!(parse("2027-03-14T09:30+01"), at(34_200, Some(3600)));
        for s in [
            "2027-03-14",
            "2027-03-14T9:30",
            "2027-03-14T24:00",
            "2027-03-14T09:30:",
            "2027-03-14T09:30:15.",
            "2027-03-14T09:30+2",
            "2027-03-14T09:30 PST",
            "2027-03-14T09:30+15:00",
            "2027-03-14T09:30é",
            "é",
            "",
        ] {
            assert_eq!(parse(s), None, "{s:?}");
        }
    }
}
