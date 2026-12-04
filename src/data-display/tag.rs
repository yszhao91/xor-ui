//! Tag 标签组件

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::style_props::{EdgeInsets, StyleProps};
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, PointerPhase, Rect, SemanticIcon, Theme, UIRenderContext, UiEvent};
use crate::general::{StyledIcon, StyledSurface, StyledText};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

// ============================================================================
// Tag 颜色
// ============================================================================

// ============================================================================
// Tag 自定义样式
// ============================================================================

pub type TagStyle = StyleProps;

// ============================================================================
// Tag 配置
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagConfig {
    pub text: String,
    pub color: TagColor,
    pub closable: bool,
    pub bordered: bool,
    pub visible: bool,
    pub style: Option<TagStyle>,
}

impl Default for TagConfig {
    fn default() -> Self {
        Self {
            text: String::new(),
            color: TagColor::Default,
            closable: false,
            bordered: true,
            visible: true,
            style: None,
        }
    }
}

impl TagConfig {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Default::default()
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn color(mut self, color: TagColor) -> Self {
        self.color = color;
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn style(mut self, style: TagStyle) -> Self {
        self.style = Some(style);
        self
    }
}

// ============================================================================
// Tag 组件
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub config: TagConfig,

    // 层级坐标系统
    #[serde(skip)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),

    // 兼容层
    pub hovered: bool,
}

impl Default for Tag {
    fn default() -> Self {
        Self::new(TagConfig::default())
    }
}

impl Tag {
    pub fn new(config: TagConfig) -> Self {
        Self {
            config,
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (80.0, 24.0),
            hovered: false,
        }
    }

    pub fn with_text(text: impl Into<String>) -> Self {
        Self::new(TagConfig::new(text))
    }

    pub fn success(text: impl Into<String>) -> Self {
        Self::new(TagConfig::new(text).color(TagColor::Success))
    }

    pub fn warning(text: impl Into<String>) -> Self {
        Self::new(TagConfig::new(text).color(TagColor::Warning))
    }

    pub fn error(text: impl Into<String>) -> Self {
        Self::new(TagConfig::new(text).color(TagColor::Error))
    }

    pub fn processing(text: impl Into<String>) -> Self {
        Self::new(TagConfig::new(text).color(TagColor::Processing))
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        let style = self
            .config
            .style
            .take()
            .unwrap_or_default()
            .size(width, height);
        self.config.style = Some(style);
        self
    }

    pub fn is_visible(&self) -> bool {
        self.config.visible
    }

    pub fn close(&mut self) {
        self.config.visible = false;
    }

    pub fn show(&mut self) {
        self.config.visible = true;
    }

    pub fn get_actual_width(&self) -> f32 {
        let style = self.config.style.unwrap_or_default();
        let font_size = style.text.font_size.unwrap_or(12.0);
        let padding = Self::resolved_padding(style);
        let text_width = font_size * self.config.text.len() as f32 * 0.6;
        let close_button_width = if self.config.closable { 16.0 } else { 0.0 };

        style
            .width
            .unwrap_or_else(|| padding.horizontal() + text_width + close_button_width)
    }

    pub fn get_actual_height(&self) -> f32 {
        let style = self.config.style.unwrap_or_default();
        style.height.unwrap_or(self.size.1)
    }

    fn event_local_point(&self, event: &UiEvent) -> Option<Point> {
        self.transform.event_point_to_local(event)
    }

    fn resolved_style(&self, theme: &Theme, width: f32, height: f32) -> StyleProps {
        let default_bg_color = if self.hovered && self.config.color == TagColor::Default {
            theme.colors.component_hover
        } else {
            self.config.color.get_bg_color(theme)
        };

        let mut style = StyleProps::new()
            .size(width, height)
            .padding_vh(0.0, 8.0)
            .background(default_bg_color)
            .border_color(self.config.color.get_border_color(theme))
            .border_width(if self.config.bordered { 1.0 } else { 0.0 })
            .border_radius(4.0)
            .color(self.config.color.get_text_color(theme))
            .font_size(12.0)
            .merge(self.config.style.unwrap_or_default())
            .size(width, height);

        if !self.config.bordered {
            style.border.width = Some(0.0);
        }

        style
    }

    fn resolved_padding(style: StyleProps) -> EdgeInsets {
        style
            .padding
            .unwrap_or_else(|| EdgeInsets::vertical_horizontal(0.0, 8.0))
    }

    fn resolved_font_size(style: StyleProps) -> f32 {
        style.text.font_size.unwrap_or(12.0)
    }

    fn text_width(&self, font_size: f32) -> f32 {
        font_size * self.config.text.len() as f32 * 0.6
    }

    fn close_button_x_range(&self) -> (f32, f32) {
        let style = self.config.style.unwrap_or_default();
        let padding = Self::resolved_padding(style);
        let font_size = Self::resolved_font_size(style);
        let start = padding.left + self.text_width(font_size) + 4.0;
        let end = self.get_actual_width() - padding.right;
        (start, end)
    }

    fn is_close_button_hit(&self, local_pos: Point) -> bool {
        let (start, end) = self.close_button_x_range();
        local_pos.x >= start && local_pos.x <= end
    }
}

// ============================================================================
// Component trait 实现
// ============================================================================

// ============================================================================
// 可选择标签
// ============================================================================

// ============================================================================
// TagClosable 兼容性
// ============================================================================

#[cfg(test)]
mod tests;

#[path = "tag/checkable.rs"]
mod checkable;
pub use checkable::CheckableTag;
pub use checkable::TagClosable;
#[path = "tag/colors.rs"]
mod colors;
pub use colors::TagColor;

#[path = "tag/painting.rs"]
mod painting;

#[path = "tag/component_contract.rs"]
mod component_contract;
