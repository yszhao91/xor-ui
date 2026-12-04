//! 菜单组件装配与运行时接口。
use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, Theme};
use crate::core::{
    EventCtx, KeyCode, OverlayController, OverlayTransition, Point, PointerPhase, Rect,
    RenderLayer, UIRenderContext, UiEvent,
};
use crate::impl_component_layout_props;

pub(crate) use super::menu_hierarchy::popup::{
    POPUP_ROW_HEIGHT, PopupRow, measure_menu_text, paint_popup_row, paint_popup_scrollbar,
    paint_popup_surface,
};
use super::menu_hierarchy::{PanelLayout, bounds, build_panels, command_key, contains, hit_test};

mod colors;
mod interaction;
mod keyboard;
mod model;
mod rendering;
mod scrolling;
mod types;
pub use types::{MenuConfig, MenuItem, MenuItemGroup, MenuMode, MenuTheme, SubMenu};

#[derive(Debug, Clone)]
pub struct Menu {
    pub config: MenuConfig,
    pub items: Vec<MenuItem>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    open_key: Option<String>,
    open_path: Vec<String>,
    hovered_key: Option<String>,
    pressed_key: Option<String>,
    clicked_key: Option<String>,
    overlay_open: bool,
    overlay: OverlayController,
    viewport: Option<Rect>,
    scroll_offsets: Vec<f32>,
    focused_panel: usize,
}

impl Component for Menu {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        if let Some(bounds) = self.overlay_bounds() {
            if self
                .overlay
                .reconcile(ctx, &mut self.overlay_open, bounds, false)
                == OverlayTransition::Closed
            {
                self.hovered_key = None;
                self.clear_open_menu();
            }
        } else {
            self.clear_open_menu();
            let _ = self
                .overlay
                .reconcile(ctx, &mut self.overlay_open, Rect::default(), true);
        }
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_menu(ctx);
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        self.dispatch_menu_event(ctx, event)
    }
}

#[cfg(test)]
mod contract_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod repeat_activation_tests;
