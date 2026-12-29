// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Renders an Isonomic View into native components. This is the crate an app embeds.
//!
//! [`ViewPane`] is a component: give it a source (whole, streamed, or as edits) and it renders
//! the view with real components from the `ui` crate. A keyed reconciler maps the node map to
//! elements; component state (input text, slider position, selection, open sections) is kept
//! per node ID and loop instance, so it survives re-renders, streaming and edits.
//!
//! The surface an app uses, all re-exported here so that it depends on this crate alone:
//!
//! - make a view: [`ViewPane::new`] or [`ViewPane::with_host`] with a [`Host`], a
//!   [`SharedHandle`] (for example [`MemoryStore::handle`]) and [`Limits`];
//! - feed it: [`ViewPane::append`] while the source streams, [`ViewPane::set_source`] to
//!   replace it, [`ViewPane::apply_edits`] with [`Edit`]s; each returns the [`Patch`]es;
//! - data and state: the host answers [`Host::data`]; [`ViewPane::reload_data`] when it
//!   changes; [`ViewPane::state`] and [`ViewPane::set_state`] by dotted path;
//! - actions and requests: the host answers [`Host::query`], [`Host::call`],
//!   [`Host::open`] and the rest, all denied unless it grants them; [`ViewEvent::Acted`]
//!   tells the app what every action did; a request answered later with [`Reply::Later`] is
//!   settled with [`ViewPane::settle`];
//! - theming: [`set_appearance`] with [`Appearance::Light`] or [`Appearance::Dark`]; the
//!   reading direction with [`set_direction`], the size with [`set_text_scale`] and motion
//!   with [`set_reduce_motion`];
//! - errors: [`ViewPane::diagnostics`] lists every problem with a position; nothing panics
//!   on a bad source.
//!
//! `docs/integration.md` walks through it, and `examples/host-demo` is an app that does it.

mod agent;
mod badge;
mod board;
mod board_moves;
mod budget;
mod buttons;
mod calendar;
mod callout;
mod carousel;
mod chart;
mod chart_hover;
mod chart_kinds;
mod clamp;
mod code_block;
mod contain;
mod contain_input;
mod contain_menu;
mod contain_modal;
mod contain_parts;
mod contain_search;
mod containers;
mod content;
mod copy;
mod dates;
mod diagram;
mod diagram_paint;
mod dialog;
mod display;
mod drawing;
mod drawing_paint;
mod embed;
mod facts;
mod field;
mod figures;
#[doc(hidden)]
pub mod fixtures;
mod follow_host;
mod follow_ups;
mod form;
mod gallery;
mod icon;
mod image;
mod inline;
mod items;
mod kbd;
mod keep_focus;
mod keys;
mod layout;
mod lists;
mod markdown;
mod math;
mod menu;
mod menu_lines;
mod named;
mod navs;
mod notes;
mod overlay;
mod pane;
mod parts;
mod plot;
mod plot_hit;
mod plot_marks;
mod reader;
mod render;
mod reveal;
mod scroll_keys;
mod select;
mod shared_watch;
mod sheet;
mod sight;
mod slot;
mod spark;
mod split;
mod states;
pub mod style;
mod table;
mod table_cols;
mod table_keys;
mod timeline;
mod timers;
mod toggle;
mod tooltip;
mod tree;
mod widgets;
mod words;

#[cfg(feature = "headless")]
pub mod baseline;
#[cfg(feature = "headless")]
pub mod headless;

pub use budget::{FrameClock, FrameReport};
pub use embed::ViewEvent;
#[doc(hidden)]
pub use inline::LinkLook;
pub use pane::ViewPane;
pub use slot::SlotContent;
pub use style::{
    Appearance, Direction, TEXT_SCALES, appearance, direction, follow_system_motion, reduce_motion,
    set_appearance, set_direction, set_reduce_motion, set_text_scale, text_scale,
};
#[doc(hidden)]
pub use table::{TablePart, TableView};
pub use views_ir::{Diagnostic, Edit, EditError, LimitKind, Limits, NodeId, Patch, Severity};
pub use views_runtime::SlotRequest;
pub use views_runtime::{
    Ask, Change, DenyAll, Effect, FixtureHost, Host, HostError, Listener, ListenerId, MemoryStore,
    Reply, Request, SharedHandle, SharedStore, Stamp, SyncedStore, Time, Tone, Value, Write,
    WriteKind,
};
#[doc(hidden)]
pub use widgets::{ComboEntity, MonthPart};
