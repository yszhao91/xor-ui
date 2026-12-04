//! Select唯一公开入口；配置、选择、几何、弹层、绘制与事件分别装配。

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{Size, TextAlign, TextBaseline, current_theme};
use crate::core::transform::Transform2D;
use crate::core::{
    EventCtx, KeyCode, OverlayController, OverlayTransition, Point, PointerPhase, Rect,
    RenderLayer, SemanticIcon, UIRenderContext, UiEvent,
};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const DEFAULT_WIDTH: f32 = 200.0;
const DROPDOWN_GAP: f32 = 4.0;
const OPTION_HEIGHT: f32 = 32.0;
const SEARCH_ROW_HEIGHT: f32 = 36.0;
const MAX_DROPDOWN_HEIGHT: f32 = 256.0;
const CLEAR_SIZE: f32 = 16.0;
const CONTROL_ICON_SIZE: f32 = 14.0;
const TAG_HEIGHT: f32 = 22.0;
const TAG_GAP: f32 = 4.0;
const TAG_PADDING_X: f32 = 8.0;

mod config;
pub use config::{SelectConfig, SelectMode, SelectOption, SelectState, SelectType};
mod model;
pub use model::Select;
mod builders;
mod component;
mod geometry;
mod interaction;
mod lifecycle;
mod render_control;
mod render_dropdown;
mod render_tags;
mod selection;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod popup_tests;

#[cfg(test)]
mod description_tests;
