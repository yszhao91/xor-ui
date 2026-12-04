//! 唯一颜色选择组件装配；原公开身份与行为由叶模块实现。
use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::transform::Transform2D;
use crate::core::{
    EventCtx, KeyCode, OverlayController, OverlayTransition, Point, PointerPhase, Rect,
    RenderLayer, SemanticIcon, UIRenderContext, UiEvent,
};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

mod builders;
mod color_math;
pub(crate) use color_math::{hex as color_to_hex, parse_hex};
mod component;
mod events;
mod fields;
mod geometry;
mod interaction;
mod model;
mod rendering;
mod spectrum;
#[cfg(test)]
mod tests;
use model::*;
pub use model::{ColorPicker, ColorPickerConfig, ColorPickerResult, ColorPickerState};
