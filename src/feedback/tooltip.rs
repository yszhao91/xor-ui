//! Tooltip 文字提示

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline};
use crate::core::{
    EventCtx, FocusEvent, KeyCode, OverlayController, OverlayTransition, Point, PointerButton,
    PointerPhase, Rect, RenderLayer, UIRenderContext, UiEvent,
};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_TRIGGER_WIDTH: f32 = 112.0;
const DEFAULT_TRIGGER_HEIGHT: f32 = 32.0;
const TOOLTIP_GAP: f32 = 8.0;
const TOOLTIP_HEIGHT: f32 = 30.0;
const TOOLTIP_PADDING_X: f32 = 12.0;
const TOOLTIP_MAX_WIDTH: f32 = 320.0;
const TOOLTIP_FONT_SIZE: f32 = 13.0;

mod builders;
mod component;
mod geometry;
mod interaction;
mod multiline;
mod placement;
mod rendering;
mod types;
pub use types::{Tooltip, TooltipConfig, TooltipPlacement, TooltipTrigger};

#[cfg(test)]
#[path = "tooltip/geometry_tests.rs"]
mod geometry_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "tooltip/surface_tests.rs"]
mod surface_tests;

#[cfg(test)]
#[path = "tooltip/arrow_geometry_tests.rs"]
mod arrow_geometry_tests;

#[cfg(test)]
#[path = "tooltip/multiline_tests.rs"]
mod multiline_tests;
