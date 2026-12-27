// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The catalog table. Version 0.1.

mod agent;
mod choice;
mod control;
mod data_views;
mod facts;
mod figures;
mod form;
mod inline;
mod input_display;
mod layout_text;
mod nav;
mod overlay;
mod picker;
mod table;

use crate::Component;
use agent::*;
pub use agent::{CONFIDENCE, STEP_STATES};
use choice::*;
use control::*;
pub use data_views::WEEK_STARTS;
use data_views::*;
use facts::*;
use figures::*;
use form::*;
use inline::*;
pub(crate) use input_display::RATIOS;
use input_display::*;
pub use layout_text::TRACKS;
use layout_text::*;
pub use nav::STEPS_STATES;
use nav::*;
use overlay::*;
use picker::*;
use table::*;

/// The agent components only the conversation tier admits, in guide order.
pub static CONVERSATION: &[Component] =
    &[STEP_TRAIL, RECOMMENDATION_CARD, RESULT_CAROUSEL, FOLLOW_UPS];

/// Every component of the base tier, in guide order.
pub static COMPONENTS: &[Component] = &[
    VIEW,
    ROW,
    COL,
    GRID,
    STACK,
    CARD,
    TITLE,
    TABS,
    TAB,
    ACCORDION,
    SECTION,
    DIVIDER,
    SPACER,
    SCROLL_AREA,
    STICKY,
    DIALOG,
    DIALOG_FOOTER,
    POPOVER,
    HEADING,
    TEXT,
    MARKDOWN,
    CODE,
    BADGE,
    KBD,
    STRONG,
    EM,
    UNDERLINE,
    STRIKE,
    MONO,
    LINK,
    CITE,
    FORM,
    FIELD,
    BUTTON,
    MENU,
    MENU_ITEM,
    MENU_RADIO,
    CONTEXT_MENU,
    TEXT_FIELD,
    TEXT_AREA,
    NUMBER_INPUT,
    CHECKBOX,
    SWITCH,
    SLIDER,
    SELECT,
    SEGMENTED_CONTROL,
    RADIO_GROUP,
    RATING,
    COMBOBOX,
    DATE_PICKER,
    TIME_PICKER,
    MONTH_PICKER,
    TAG_INPUT,
    COLOR_PICKER,
    CODE_INPUT,
    STAT,
    LABEL_PART,
    TABLE,
    COLUMN,
    LIST,
    TIMELINE,
    CALENDAR,
    BOARD,
    FACTS,
    FACT,
    SOURCES,
    PAGINATION,
    STEPS,
    BREADCRUMB,
    TREE,
    PROGRESS,
    PROGRESS_RING,
    CHART,
    ICON,
    AVATAR,
    IMAGE,
    CALLOUT,
    TOOLTIP,
    SLOT,
    SKELETON,
    SPINNER,
    TIMER,
    IF,
    ELSE,
    FOR,
];
