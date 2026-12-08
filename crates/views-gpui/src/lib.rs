// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Renders an Isonomic View into native components.
//!
//! [`ViewPane`] is a component: give it a source (whole, streamed, or as edits) and it renders
//! the view with real components from the `ui` crate. A keyed reconciler maps the node map to
//! elements; component state (input text, slider position, selection, open sections) is kept
//! per node ID and loop instance, so it survives re-renders, streaming and edits.

mod chart;
mod clamp;
mod dates;
mod dialog;
mod display;
mod field;
mod figures;
pub mod fixtures;
mod form;
mod image;
mod inline;
mod keys;
mod layout;
mod menu;
mod overlay;
mod pane;
mod plot;
mod render;
mod select;
mod slot;
mod spark;
pub mod style;
mod table;
mod timers;
mod widgets;

#[cfg(feature = "headless")]
pub mod headless;

pub use inline::LinkLook;
pub use pane::{FrameClock, ViewPane};
pub use slot::SlotContent;
pub use table::{TablePart, TableView};
pub use views_runtime::SlotRequest;
pub use widgets::{ComboEntity, MonthPart};
