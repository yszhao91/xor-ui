//! 按钮类型、变体、形状和状态；原公开枚举与serde语义不变。
use super::{get_button_bg_color, get_button_border_color, get_button_text_color};
use crate::core::{Theme, color_type::ComponentColor};
use serde::{Deserialize, Serialize};
/// 按钮变体 (Ant Design 5.21.0+)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ButtonVariant {
    /// 实心按钮 (填充背景)
    Solid,
    /// 描边按钮 (仅边框)
    #[default]
    Outlined,
    /// 虚线按钮 (虚线边框)
    Dashed,
    /// 填充按钮 (浅色填充背景)
    Filled,
    /// 文本按钮 (无边框无背景)
    Text,
    /// 链接按钮 (链接样式)
    Link,
}

// ============================================================================
// 按钮类型 (保留作为语法糖)
// ============================================================================

/// 按钮类型 (语法糖，映射到 Color + Variant)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ButtonType {
    /// 默认按钮 (default + outlined)
    #[default]
    Default,
    /// 主要按钮 (primary + solid)
    Primary,
    /// 虚线按钮 (default + dashed)
    Dashed,
    /// 文本按钮 (default + text)
    Text,
    /// 链接按钮 (primary + link)
    Link,
}

impl ButtonType {
    /// 转换为 Color + Variant 组合
    pub fn to_color_variant(&self) -> (ComponentColor, ButtonVariant) {
        match self {
            ButtonType::Default => (ComponentColor::default(), ButtonVariant::Outlined),
            ButtonType::Primary => (ComponentColor::primary(), ButtonVariant::Solid),
            ButtonType::Dashed => (ComponentColor::default(), ButtonVariant::Dashed),
            ButtonType::Text => (ComponentColor::default(), ButtonVariant::Text),
            ButtonType::Link => (ComponentColor::primary(), ButtonVariant::Link),
        }
    }

    /// 获取背景色 (保留用于向后兼容)
    pub fn get_bg_color(&self, theme: &Theme, state: &ButtonState, disabled: bool) -> [f32; 4] {
        let (color, variant) = self.to_color_variant();
        get_button_bg_color(color, variant, state, disabled, theme)
    }

    /// 获取边框颜色 (保留用于向后兼容)
    pub fn get_border_color(&self, theme: &Theme, state: &ButtonState, disabled: bool) -> [f32; 4] {
        let (color, variant) = self.to_color_variant();
        get_button_border_color(color, variant, state, disabled, theme)
    }

    /// 获取文字颜色 (保留用于向后兼容)
    pub fn get_text_color(&self, theme: &Theme, state: &ButtonState, disabled: bool) -> [f32; 4] {
        let (color, variant) = self.to_color_variant();
        get_button_text_color(color, variant, state, disabled, theme)
    }

    /// 是否需要边框
    pub fn has_border(&self) -> bool {
        !matches!(self, ButtonType::Text | ButtonType::Link)
    }

    /// 是否虚线边框
    pub fn is_dashed(&self) -> bool {
        matches!(self, ButtonType::Dashed)
    }
}

/// 按钮形状
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ButtonShape {
    /// 默认形状
    #[default]
    Default,
    /// 圆形
    Circle,
    /// 圆角矩形
    Round,
}

impl ButtonShape {
    /// 获取圆角值 (Ant Design 5.x: 默认 6px)
    pub fn get_radius(&self, _theme: &Theme, height: f32) -> f32 {
        match self {
            ButtonShape::Default => 6.0, // 固定为 6px (Ant Design 规范)
            ButtonShape::Circle => height / 2.0,
            ButtonShape::Round => height / 2.0,
        }
    }
}

// ============================================================================
/// 按钮状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ButtonState {
    /// 默认状态
    #[default]
    Default,
    /// 悬停状态
    Hover,
    /// 按下状态
    Active,
    /// 按压状态
    Pressed,
    /// 聚焦状态
    Focus,
    /// 禁用状态
    Disabled,
    /// 加载状态
    Loading,
}
