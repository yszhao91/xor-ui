//! 面向专业桌面软件的通用命令发现面板。

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{
    EventCtx, KeyCode, Point, PointerPhase, Rect, RenderLayer, SemanticIcon, UIRenderContext,
    UiEvent,
};
use crate::impl_component_layout_props;

const SEARCH_HEIGHT: f32 = 44.0;
const FOOTER_HEIGHT: f32 = 28.0;

mod component;
mod events;
mod model;
#[cfg(test)]
mod presentation_tests;
mod rendering;
mod types;
pub use types::{CommandPaletteConfig, CommandPaletteItem};

/// 可由菜单、快捷键或应用命令打开的通用命令面板。
#[derive(Debug, Clone)]
pub struct CommandPalette {
    pub config: CommandPaletteConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    items: Vec<CommandPaletteItem>,
    query: String,
    open: bool,
    active_result: usize,
    invoked_action: Option<String>,
    overlay: crate::core::OverlayController,
}
