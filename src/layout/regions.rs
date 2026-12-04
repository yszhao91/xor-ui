//! Layout 布局组件
//!
//! 提供页面级整体布局，包含 Header、Sider、Content、Footer 等子组件

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::{
    ApplicationAction, EventCtx, Point, PointerPhase, Rect, UIRenderContext, UiEvent,
};
use serde::{Deserialize, Serialize};

const WINDOW_DRAG_THRESHOLD: f32 = 6.0;

/// Layout 主题
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutTheme {
    Light,
    Dark,
}

/// Layout 配置
#[derive(Debug, Clone, Default)]
pub struct LayoutConfig {
    pub has_sider: bool,
    pub style: LayoutStyle,
}

/// Layout 样式
#[derive(Debug, Clone)]
pub struct LayoutStyle {
    pub background: [f32; 4],
    pub padding: f32,
}

impl Default for LayoutStyle {
    fn default() -> Self {
        Self {
            background: [0.96, 0.96, 0.96, 1.0], // #f5f5f5
            padding: 0.0,
        }
    }
}

/// Layout 主容器
#[derive(Debug, Clone)]
pub struct Layout {
    pub config: LayoutConfig,
    pub transform: ComponentTransform,
    pub size: (f32, f32),
    pub layout_props: LayoutProps,
}

impl Component for Layout {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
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
        ctx.fill_rounded_rect(
            Rect::new(0.0, 0.0, self.size.0, self.size.1),
            self.size.0,
            self.size.1,
            0.0,
            self.config.style.background,
        );
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        _event: &UiEvent,
    ) -> EventPropagation {
        EventPropagation::Continue
    }

    fn layout_props(&self) -> &LayoutProps {
        &self.layout_props
    }

    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        &mut self.layout_props
    }
}

impl Layout {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        let mut transform = ComponentTransform::default();
        transform.set_position(x, y);
        Self {
            config: LayoutConfig::default(),
            transform,
            size: (width, height),
            layout_props: LayoutProps::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutSide {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutMode {
    Horizontal,
    Vertical,
}

#[cfg(test)]
mod tests;

#[path = "regions/header.rs"]
mod header;
pub use header::Header;
pub use header::HeaderConfig;
pub use header::HeaderStyle;
pub use header::WindowDragEvent;
#[path = "regions/footer.rs"]
mod footer;
pub use footer::Footer;
pub use footer::FooterConfig;
pub use footer::FooterStyle;
#[path = "regions/content.rs"]
mod content;
pub use content::Content;
pub use content::ContentConfig;
pub use content::ContentStyle;
#[path = "regions/sider.rs"]
mod sider;
pub use sider::Sider;
pub use sider::SiderConfig;
pub use sider::SiderStyle;
