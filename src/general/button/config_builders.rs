//! 原配置Builder入口；保留显式color/variant优先级与全部回调设置。
use super::{ButtonConfig, ButtonShape, ButtonStyle, ButtonType, ButtonVariant};
use crate::core::{IconPosition, Size, color_type::ComponentColor};
impl ButtonConfig {
    /// 创建新按钮
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Default::default()
        }
    }

    /// 设置按钮类型 (语法糖)
    pub fn button_type(mut self, button_type: ButtonType) -> Self {
        self.button_type = button_type;
        self
    }

    /// 设置按钮颜色 (新系统)
    pub fn color(mut self, color: ComponentColor) -> Self {
        self.color = Some(color);
        self
    }

    /// 设置按钮变体 (新系统)
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// 设置形状
    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.shape = shape;
        self
    }

    /// 设置尺寸
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// 设置为危险确认按钮
    pub fn danger_confirm(mut self, message: impl Into<String>) -> Self {
        self.danger_confirm = Some(message.into());
        self
    }

    /// 设置禁用
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 设置加载状态
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// 设置图标（Unicode字符）
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(crate::core::icon::IconType::Unicode(icon.into()));
        self
    }

    /// 设置Lucide图标
    pub fn lucide_icon(mut self, icon: crate::general::icons::Icon) -> Self {
        if let Some(svg) = icon.to_svg() {
            self.icon = Some(crate::core::icon::IconType::Svg(svg));
        }
        self
    }

    /// 设置SVG图标
    pub fn svg_icon(mut self, svg: impl Into<String>) -> Self {
        self.icon = Some(crate::core::icon::IconType::Svg(svg.into()));
        self
    }

    pub fn semantic_icon(mut self, icon: crate::core::SemanticIcon) -> Self {
        self.icon = Some(crate::core::icon::IconType::Semantic(icon));
        self
    }

    /// 设置图标位置
    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.icon_position = position;
        self
    }

    /// 设置块级按钮
    pub fn block(mut self, block: bool) -> Self {
        self.block = block;
        self
    }

    pub fn ghost(mut self, ghost: bool) -> Self {
        self.ghost = ghost;
        self
    }

    /// 设置点击回调
    pub fn on_click(mut self, f: impl Fn() + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }

    /// 设置双击回调
    pub fn on_double_click(mut self, f: impl Fn() + 'static) -> Self {
        self.on_double_click = Some(Box::new(f));
        self
    }

    /// 设置鼠标进入回调
    pub fn on_mouse_enter(mut self, f: impl Fn() + 'static) -> Self {
        self.on_mouse_enter = Some(Box::new(f));
        self
    }

    /// 设置鼠标离开回调
    pub fn on_mouse_leave(mut self, f: impl Fn() + 'static) -> Self {
        self.on_mouse_leave = Some(Box::new(f));
        self
    }

    /// 设置聚焦回调
    pub fn on_focus(mut self, f: impl Fn() + 'static) -> Self {
        self.on_focus = Some(Box::new(f));
        self
    }

    /// 设置失焦回调
    pub fn on_blur(mut self, f: impl Fn() + 'static) -> Self {
        self.on_blur = Some(Box::new(f));
        self
    }

    /// 设置自定义样式
    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = Some(style);
        self
    }
}
