// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Runs the playground. `--help` lists the arguments.

use std::process::ExitCode;

use ui::AppContext;
use views_playground::{Args, Playground, USAGE};

fn main() -> ExitCode {
    let args = match Args::parse(std::env::args().skip(1)) {
        Ok(a) if a.help => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    // A file that cannot be read is an error before any window opens.
    let source = match &args.file {
        Some(path) => match std::fs::read_to_string(path) {
            Ok(s) => Some(s),
            Err(e) => {
                eprintln!("could not read {}: {e}", path.display());
                return ExitCode::FAILURE;
            }
        },
        None => None,
    };
    ui::application()
        .with_assets(ui::assets::AllAssets)
        .run(move |cx| {
            ui::init(cx);
            let options = ui::WindowOptions {
                window_bounds: Some(ui::WindowBounds::centered(
                    ui::size(ui::px(1280.), ui::px(820.)),
                    cx,
                )),
                ..Default::default()
            };
            if let Err(e) = ui::open_window(options, cx, |window, cx| {
                cx.new(|cx| {
                    let mut p = Playground::new(window, cx);
                    if let Some(src) = &source {
                        p.load(src, window, cx);
                    }
                    if args.replay {
                        p.start_replay_with(args.speed, args.stop_at, cx);
                    }
                    if let Some((x, y)) = args.press {
                        p.press_when_ready(x, y, cx);
                    }
                    p
                })
            }) {
                eprintln!("could not open the playground window: {e}");
            }
        });
    ExitCode::SUCCESS
}
