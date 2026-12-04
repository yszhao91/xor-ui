//! 共用资源选择器装配；只展示宿主提供的资产，不拥有加载器或作者事务。
use crate::core::{
    Component, ComponentId, ComponentTransform, EventCtx, EventPropagation, KeyCode, LayoutProps,
    OverlayController, OverlayTransition, Point, PointerPhase, Rect, RenderLayer, Transform2D,
    UIRenderContext, UiEvent, t,
};
use crate::data_entry::{Input, InputConfig, Select, SelectConfig};
use crate::general::{AssetItem, AssetItemView, AssetType, Button, ButtonConfig};
use crate::impl_component_layout_props;

mod component;
mod events;
mod geometry;
mod model;
#[cfg(test)]
mod preview_tests;
mod rendering;
#[cfg(test)]
mod tests;

pub use model::{AssetPicker, AssetPickerEntry, AssetPickerResult};
