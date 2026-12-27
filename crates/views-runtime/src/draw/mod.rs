// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The headless parts of `Drawing` and `Diagram`: path data and where a diagram's nodes go.

mod layout;
mod path;

pub use layout::{Layout, MAX_EDGES, MAX_NODES, layout_flow, layout_tree};
pub use path::{MAX_SEGMENTS, PathData, Pt, Seg, parse_path};

/// Reads a view box: min-x, min-y, width, height, the last two above zero.
pub fn view_box(v: &str) -> Option<[f64; 4]> {
    let n: Vec<f64> = v
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let b: [f64; 4] = n.try_into().ok()?;
    (b.iter().all(|x| x.is_finite()) && b[2] > 0.0 && b[3] > 0.0).then_some(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_boxes() {
        assert_eq!(view_box("0 0 100 50"), Some([0.0, 0.0, 100.0, 50.0]));
        assert_eq!(view_box("0,0,1,1"), Some([0.0, 0.0, 1.0, 1.0]));
        assert!(view_box("0 0 0 10").is_none());
        assert!(view_box("0 0 10").is_none());
        assert!(view_box("a b c d").is_none());
    }
}
