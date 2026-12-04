use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::{
    EventCtx, KeyCode, OverlayController, OverlayTransition, Point, PointerButton, PointerPhase,
    Rect, RenderLayer, SemanticIcon, UIRenderContext, UiEvent,
};
use crate::impl_component_layout_props;

const MENU_PADDING: f32 = 4.0;

mod builders;
mod cascade;
mod component;
mod geometry;
mod interaction;
mod keyboard;
mod lifecycle;
mod model;
mod opening;
mod presentation;

use crate::navigation::menu::{
    POPUP_ROW_HEIGHT, PopupRow, measure_menu_text, paint_popup_row, paint_popup_scrollbar,
    paint_popup_surface,
};
pub use model::ContextMenuItem;
use presentation::{render_menu_surface, union_rect};

#[derive(Debug, Clone)]
pub struct ContextMenuConfig {
    pub menu_width: f32,
    pub submenu_width: f32,
    pub item_height: f32,
    pub trigger_on_right_click: bool,
}

impl Default for ContextMenuConfig {
    fn default() -> Self {
        Self {
            menu_width: 196.0,
            submenu_width: 184.0,
            item_height: POPUP_ROW_HEIGHT,
            trigger_on_right_click: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ContextMenu {
    pub config: ContextMenuConfig,
    pub items: Vec<ContextMenuItem>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    open: bool,
    /// Up打开原菜单时仅消费同button的下一尾Click；新Down或关闭清理。
    opening_release_button: Option<PointerButton>,
    anchor: Point,
    /// 附着式菜单的触发范围；参与同一弹层的外部点击判断，非第二个弹层。
    trigger_region: Option<Rect>,
    selection_path: Vec<String>,
    focused_depth: usize,
    expanded_depth: usize,
    viewport: Option<Rect>,
    clicked_key: Option<String>,
    overlay: OverlayController,
    scroll_offsets: Vec<f32>,
}

#[cfg(test)]
mod contract_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod repeat_activation_tests;

#[cfg(test)]
mod opening_release_tests;

#[cfg(test)]
mod opening_owner_tests;
