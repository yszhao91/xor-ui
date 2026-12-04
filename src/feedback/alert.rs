//! 稳定的语义反馈控件；几何、裁剪、绘制和命中共用同一个组件合同。
use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::interaction::PointerPhase;
use crate::core::layout_props::LayoutProps;
use crate::core::semantic_type::SemanticType;
use crate::core::theme::{TextAlign, TextBaseline};
use crate::core::{EventCtx, Point, Rect, SemanticIcon, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};
mod model;
pub use model::{Alert, AlertConfig, AlertStyle};
mod builders;
mod component;
mod geometry;
mod rendering;
#[cfg(test)]
mod tests;
