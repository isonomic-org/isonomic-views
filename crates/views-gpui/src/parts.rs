// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The state entities of the components that keep one beside the controls: a carousel's, a
//! split's and a gallery's. Each is held per node instance, so it goes when the node does.

use ui::{Entity, component::carousel::CarouselState};

pub(crate) enum Part {
    Carousel(Entity<CarouselState>),
    Split(Entity<crate::split::SplitState>),
    Gallery(Entity<crate::gallery::GalleryState>),
}
