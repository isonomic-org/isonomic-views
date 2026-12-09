// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The entities that hold a rendered control's state, for tests and hosts that drive them.

use ui::{
    Entity,
    component::{
        date_picker::DatePickerState, input::InputState, input::TextareaState, slider::SliderState,
        time_picker::TimePickerState,
    },
};
use views_ir::NodeId;

use super::{Slot, ViewPane};

impl ViewPane {
    #[doc(hidden)]
    /// The entity holding a slider's state, if that node is rendered.
    pub fn slider(&self, id: NodeId) -> Option<Entity<SliderState>> {
        self.held
            .iter()
            .find(|((n, _), _)| *n == id)
            .and_then(|(_, h)| match &h.slot {
                Slot::Slider(e) => Some(e.clone()),
                _ => None,
            })
    }

    #[doc(hidden)]
    /// The entity holding a text or number input's state.
    pub fn input(&self, id: NodeId) -> Option<Entity<InputState>> {
        self.held
            .iter()
            .find(|((n, _), _)| *n == id)
            .and_then(|(_, h)| match &h.slot {
                Slot::Input(e) | Slot::Number(e) => Some(e.clone()),
                _ => None,
            })
    }

    #[doc(hidden)]
    /// The entity holding the digits of a `CodeInput` (its first instance).
    pub fn code(&self, id: NodeId) -> Option<Entity<ui::component::input::OtpState>> {
        self.held
            .iter()
            .find(|((n, _), _)| *n == id)
            .and_then(|(_, h)| match &h.slot {
                Slot::Code(e, ..) => Some(e.clone()),
                _ => None,
            })
    }

    #[doc(hidden)]
    /// The entity holding the state of a `Combobox` or of a `Select` that takes several.
    pub fn combobox(&self, id: NodeId) -> Option<Entity<crate::widgets::ComboEntity>> {
        self.held
            .iter()
            .find(|((n, _), _)| *n == id)
            .and_then(|(_, h)| match &h.slot {
                Slot::Combo(e, _) => Some(e.clone()),
                _ => None,
            })
    }

    #[doc(hidden)]
    /// The entity holding a date picker's state.
    pub fn date_picker(&self, id: NodeId) -> Option<Entity<DatePickerState>> {
        self.held
            .iter()
            .find(|((n, _), _)| *n == id)
            .and_then(|(_, h)| match &h.slot {
                Slot::Date(e, ..) => Some(e.clone()),
                _ => None,
            })
    }

    #[doc(hidden)]
    /// The entity holding a time picker's state.
    pub fn time_picker(&self, id: NodeId) -> Option<Entity<TimePickerState>> {
        self.held
            .iter()
            .find(|((n, _), _)| *n == id)
            .and_then(|(_, h)| match &h.slot {
                Slot::Time(e, _) => Some(e.clone()),
                _ => None,
            })
    }

    #[doc(hidden)]
    /// The entity holding a multi-line input's state.
    pub fn text_area(&self, id: NodeId) -> Option<Entity<TextareaState>> {
        self.held
            .iter()
            .find(|((n, _), _)| *n == id)
            .and_then(|(_, h)| match &h.slot {
                Slot::Area(e) => Some(e.clone()),
                _ => None,
            })
    }
}
