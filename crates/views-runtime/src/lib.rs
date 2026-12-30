// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Live state for Isonomic Views.
//!
//! Three scopes: `local` (per viewer, not saved), `shared` (saved with the view, identical for
//! every viewer, behind [`SharedStore`]) and `data` (read from the [`Host`]); a fourth,
//! `request`, tells a view whether a request to the host is pending or failed. Bindings are
//! cached with the state paths they read; a write invalidates only the bindings that depend
//! on it. Actions are declarative, and anything that reaches outside goes through the host,
//! which denies by default.

mod act;
mod action_args;
mod action_names;
mod actions;
mod aim;
mod ask;
mod branch;
mod chart;
mod chart_sample;
mod chart_text;
mod chart_tidy;
mod checked;
mod clock;
mod colors;
mod context;
pub mod draw;
mod figures;
mod files;
mod flood;
mod form;
mod form_scope;
mod held;
mod history;
mod host;
mod image;
mod keys;
mod listen;
mod load;
pub mod markdown;
pub mod math;
mod more;
mod more_actions;
mod open_target;
mod outbound;
mod pattern;
mod picture;
mod random;
mod rate;
mod reorder;
mod request;
mod request_end;
mod request_hooks;
mod rules;
mod runtime;
mod saved;
mod slot;
mod store;
mod sync;
mod table;
mod table_cells;
mod watchers;

pub use act::Act;
pub use action_args::action_arity;
pub use actions::{ACTIONS, Effect};
pub use ask::{Ask, MAX_LABEL_CHARS, MAX_NOTICE_CHARS, MAX_NOTICES, Tone};
pub use branch::Chain;
pub use chart::{
    ChartData, Series, chart_data, extent, num_text, series_of, share_of, span_extent, spans,
    tick_text, ticks,
};
pub use chart_sample::{
    MAX_DOTS, MAX_POINTS, MAX_SPOKES, MAX_STAGES, MIN_SERIES_POINTS, chart_cap, cut, downsample,
};
pub use chart_text::{NO_VALUE, chart_kind_name, chart_point, chart_summary};
pub use chart_tidy::{
    GAPPED, MAX_SLICES, OTHER, Tidied, chart_is_empty, nearest, order_by_x, sizes_of, tidy,
};
pub use clock::{MAX_TIMERS, MIN_TIMER_SECONDS, Time};
pub use colors::{PALETTE, PICKER_COLORS, offered_colors, picked_color};
pub use context::{HOST, HostContext, TEXT_SCALES, WORDS, Words, english_word};
pub use figures::{
    Delta, FORMATS, Trend, format_or_text, format_or_text_in, format_value, format_value_in,
    progress_text, progress_value, ring_value, series_color, stat_delta, stat_delta_in, stat_text,
    stat_text_in,
};
pub use files::{FilePick, MAX_FILE_BYTES, MAX_FILES, size_text, takes};
pub use flood::{MAX_UNASKED_NOTICES_PER_MINUTE, MAX_UNASKED_QUERIES_PER_MINUTE};
pub use form::{FORM_FIELDS, MAX_FORM_FIELDS, TOO_MANY_FIELDS_TEXT, is_form_field};
pub use held::{DISABLING, OWN_SCOPE};
pub use history::MAX_UNDO;
pub use host::{DenyAll, FixtureHost, Host, HostError, Tier};
pub use image::{HostImage, MAX_IMAGE_BYTES, is_location};
pub use keys::{
    MAX_KEYS, MODIFIERS, NAMED_KEYS, ON_BLUR, ON_FOCUS, ON_HOVER, ON_KEY, is_typing, key_name,
    option_key, parse_key,
};
pub use listen::{Change, Listener, ListenerId, Listeners};
pub use load::ON_LOAD;
pub use open_target::{OpenTarget, TargetKind, target_kind};
pub use outbound::{
    Download, MAX_CONTEXT_CHARS, MAX_COPY_CHARS, MAX_DOWNLOAD_CHARS, MAX_FILE_NAME_CHARS,
    MAX_MESSAGE_CHARS, Message, PRESSES, file_name,
};
pub use pattern::{PATTERNS, pattern_holds, pattern_text};
pub use picture::MAX_IMAGE_PIXELS;
pub use reorder::{moved, reorder_event};
pub use request::{MAX_WAITING, Reply, Request};
pub use rules::{
    CODE_LENGTH, MAX_CODE_LENGTH, Problem, REQUIRED_TEXT, code_digits, code_length, day_of,
    format_time, moment_of, month_name, month_name_in, month_of, parse_time, span_of, year_month,
};
pub use runtime::{Frame, INLINE_ATOMS, INLINE_TAGS, Inst, Run, RunStyle, Runtime, cut_text};
pub use saved::{MAX_SAVED_BYTES, SAVE_AFTER};
pub use slot::SlotRequest;
pub use store::{MemoryStore, SharedHandle, SharedStore};
pub use sync::{MAX_CLOCK, Stamp, SyncedStore, Write, WriteKind};
pub use table::{Page, Sort, order, page, page_text, page_text_in};
pub use table_cells::{Total, cell, cell_text, cell_text_in, filter_text, keeps};
pub use views_expr::Value;
pub use watchers::{MAX_WATCH_ROUNDS, ON_CHANGE, WATCH};
