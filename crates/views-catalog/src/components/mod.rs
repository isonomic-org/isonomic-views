// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The catalog table. Version 0.1.

mod agent;
mod buttons;
mod choice;
mod content;
mod control;
mod data_views;
mod drawing;
mod facts;
mod figures;
mod files;
mod form;
mod inline;
mod input_display;
mod layout_text;
mod lists;
mod nav;
mod overlay;
mod panes;
mod picker;
mod table;

use crate::Component;
use agent::*;
pub use agent::{CONFIDENCE, STEP_STATES};
use buttons::*;
use choice::*;
use content::*;
use control::*;
pub use data_views::WEEK_STARTS;
use data_views::*;
pub use drawing::MARKS;
use drawing::*;
use facts::*;
use figures::*;
use files::*;
use form::*;
use inline::*;
pub(crate) use input_display::RATIOS;
use input_display::*;
pub use layout_text::TRACKS;
use layout_text::*;
use lists::*;
pub use nav::STEPS_STATES;
use nav::*;
use overlay::*;
use panes::*;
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
    SPLIT,
    SPLIT_PANE,
    DIALOG,
    DIALOG_FOOTER,
    POPOVER,
    SHEET,
    HEADING,
    TEXT,
    MARKDOWN,
    CODE,
    MATH,
    QUOTE,
    FIGURE,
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
    BUTTON_GROUP,
    SPLIT_BUTTON,
    MENU,
    MENU_ITEM,
    MENU_RADIO,
    MENU_GROUP,
    CONTEXT_MENU,
    TEXT_FIELD,
    TEXT_AREA,
    NUMBER_INPUT,
    CHECKBOX,
    CHECKBOX_GROUP,
    SWITCH,
    SLIDER,
    SELECT,
    SEGMENTED_CONTROL,
    TOGGLE,
    TOGGLE_GROUP,
    RADIO_GROUP,
    RATING,
    COMBOBOX,
    DATE_PICKER,
    TIME_PICKER,
    MONTH_PICKER,
    TAG_INPUT,
    COLOR_PICKER,
    CODE_INPUT,
    FILE_INPUT,
    STAT,
    LABEL_PART,
    TABLE,
    COLUMN,
    LIST,
    ITEM,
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
    DRAWING,
    RECT,
    CIRCLE,
    LINE,
    PATH,
    CAPTION,
    GROUP,
    DIAGRAM,
    NODE,
    EDGE,
    ICON,
    AVATAR,
    AVATAR_GROUP,
    IMAGE,
    CAROUSEL,
    GALLERY,
    CALLOUT,
    EMPTY,
    TOOLTIP,
    SLOT,
    SKELETON,
    SPINNER,
    TIMER,
    WATCH,
    IF,
    ELSE,
    FOR,
    DEFINE,
];
