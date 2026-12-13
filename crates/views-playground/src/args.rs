// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The playground's command line, so a view at a given point of a stream is one command:
//! `--file` opens a view, `--replay` streams it at once, `--speed` sets the characters fed per
//! tick, `--stop-at` stops the stream at a byte, and `--press` presses a point of the window
//! once the stream is in. Arguments come in any order.

use std::path::PathBuf;

use crate::REPLAY_CHUNK;

/// The usage text, one line per argument.
pub const USAGE: &str = "usage: views-playground [options]
  --file <path>      open the view in this file
  --replay           stream the view in at once, as a model would
  --speed <n>        characters fed per tick of the stream (default 6)
  --stop-at <byte>   stop the stream at this byte (moved back to a character's start)
  --press <x,y>      press the window at this point once the stream is in
  --help             show this text";

/// What the command line asked for. Fields may be added.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Args {
    pub file: Option<PathBuf>,
    pub replay: bool,
    /// Characters fed per tick.
    pub speed: usize,
    pub stop_at: Option<usize>,
    /// A point of the window, in pixels from its top left.
    pub press: Option<(f32, f32)>,
    pub help: bool,
}

impl Args {
    /// Read the arguments after the program's name. An unknown argument, a missing value or
    /// a value that does not read is an error that names it.
    pub fn parse<I, S>(args: I) -> Result<Args, String>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut out = Args {
            speed: REPLAY_CHUNK,
            ..Args::default()
        };
        let mut it = args.into_iter().map(Into::into);
        while let Some(a) = it.next() {
            let mut value = |name: &str| it.next().ok_or(format!("{name} needs a value"));
            match a.as_str() {
                "--file" => out.file = Some(PathBuf::from(value("--file")?)),
                "--replay" => out.replay = true,
                "--speed" => {
                    let v = value("--speed")?;
                    out.speed = (v.parse::<usize>().ok())
                        .filter(|n| *n > 0)
                        .ok_or(format!("--speed {v}: give a whole number above 0"))?;
                }
                "--stop-at" => {
                    let v = value("--stop-at")?;
                    let at = v
                        .parse()
                        .map_err(|_| format!("--stop-at {v}: give a byte"))?;
                    out.stop_at = Some(at);
                }
                "--press" => {
                    let v = value("--press")?;
                    out.press = Some(point(&v).ok_or(format!("--press {v}: give x,y"))?);
                }
                "--help" | "-h" => out.help = true,
                other => return Err(format!("unknown argument {other}")),
            }
        }
        Ok(out)
    }
}

fn point(v: &str) -> Option<(f32, f32)> {
    let (x, y) = v.split_once(',')?;
    let (x, y): (f32, f32) = (x.trim().parse().ok()?, y.trim().parse().ok()?);
    (x.is_finite() && y.is_finite() && x >= 0.0 && y >= 0.0).then_some((x, y))
}
