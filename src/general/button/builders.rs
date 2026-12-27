//! 原按钮构造/Builder与尺寸查询；不新增第二配置状态。
use super::metrics::*;
use super::{Button, ButtonConfig, ButtonState, ButtonType};
use crate::core::{
    IconPosition, color_type::ComponentColor, component::ComponentTransform,
    layout_props::LayoutProps, theme::current_theme,
};
use uuid::Uuid;
impl Button {
    /// 创建新按钮
    pub fn new(config: ButtonConfig) -> Self {
        let theme = current_theme();

        // 根据配置计算初始尺寸
        let initial_height = get_button_height(config.size, &theme);
        let initial_width = 100.0; // 默认宽度，会在首次渲染时根据内容调整

        Self {
            config,
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            explicit_size: false,
            size: (initial_width, initial_height),
            component_id: Uuid::new_v4(),
            cached_text_width: None,
            cached_icon_width: None,
            cached_content_width: None,
            loading_start: None,
            loading_phase: 0.,
            state: ButtonState::Default,
            hovered: false,
            focused: false,
            clicked: false,
        }
    }

    /// 创建默认按钮
    pub fn default_button() -> Self {
        Self::new(ButtonConfig::default())
    }

    pub fn id(&self) -> crate::core::ComponentId {
        self.component_id
    }

    /// 创建主要按钮
    pub fn primary(text: impl Into<String>) -> Self {
        Self::new(ButtonConfig::new(text).button_type(ButtonType::Primary))
    }

    /// 创建危险按钮
    pub fn danger(text: impl Into<String>) -> Self {
        Self::new(ButtonConfig::new(text).color(ComponentColor::danger()))
    }

    /// 创建文字按钮
    pub fn text(text: impl Into<String>) -> Self {
        Self::new(ButtonConfig::new(text).button_type(ButtonType::Text))
    }

    /// 创建链接按钮
    pub fn link(text: impl Into<String>) -> Self {
        Self::new(ButtonConfig::new(text).button_type(ButtonType::Link))
    }

    /// 创建虚线按钮
    pub fn dashed(text: impl Into<String>) -> Self {
        Self::new(ButtonConfig::new(text).button_type(ButtonType::Dashed))
    }

    /// 设置位置
    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    /// 设置尺寸
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self.explicit_size = true;
        self.config.style = Some(self.config.style.unwrap_or_default().size(width, height));
        self
    }

    /// 设置禁用状态
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.config.disabled = disabled;
        self
    }

    /// 设置加载状态
    pub fn loading(mut self, loading: bool) -> Self {
        self.config.loading = loading;
        self
    }

    /// 设置危险状态
    /// 设置危险按钮（使用 Error 颜色）
    pub fn set_danger(mut self, danger: bool) -> Self {
        if danger {
            self.config.color = Some(ComponentColor::danger());
        }
        self
    }

    /// 设置块级按钮
    pub fn block(mut self, block: bool) -> Self {
        self.config.block = block;
        self
    }

    pub fn ghost(mut self, ghost: bool) -> Self {
        self.config.ghost = ghost;
        self
    }

    /// 设置图标
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.config.icon = Some(crate::core::icon::IconType::Unicode(icon.into()));
        self
    }

    /// 设置Lucide图标
    pub fn lucide_icon(mut self, icon: crate::general::icons::Icon) -> Self {
        if let Some(svg) = icon.to_svg() {
            self.config.icon = Some(crate::core::icon::IconType::Svg(svg));
        }
        self
    }

    /// 设置SVG图标
    pub fn svg_icon(mut self, svg: impl Into<String>) -> Self {
        self.config.icon = Some(crate::core::icon::IconType::Svg(svg.into()));
        self
    }

    pub fn semantic_icon(mut self, icon: crate::core::SemanticIcon) -> Self {
        self.config.icon = Some(crate::core::icon::IconType::Semantic(icon));
        self
    }

    /// 设置图标位置
    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.config.icon_position = position;
        self
    }

    /// 获取实际宽度
    pub fn get_actual_width(&self) -> f32 {
        let _theme = current_theme();
        let padding_x = get_button_padding_x(self.config.size) * 2.0;
        let icon_gap = if self.config.icon.is_some() {
            get_button_icon_gap(self.config.size)
        } else {
            0.0
        };
        let icon_width = if self.config.icon.is_some() {
            14.0
        } else {
            0.0
        };
        let text_width = 14.0 * self.config.text.len() as f32; // 粗略估算
        let width = padding_x + icon_gap + icon_width + text_width;

        if self.config.block || self.explicit_size {
            self.size.0
        } else {
            width
        }
    }

    /// 获取实际高度
    pub fn get_actual_height(&self) -> f32 {
        get_button_height(self.config.size, &current_theme())
    }
}
