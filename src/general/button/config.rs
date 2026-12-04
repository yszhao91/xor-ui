//! 按钮序列化配置与原Clone/Default合同。
use super::{ButtonShape, ButtonStyle, ButtonType, ButtonVariant};
use crate::core::{IconPosition, Size, color_type::ComponentColor};
use serde::{Deserialize, Serialize};
/// 按钮配置
#[derive(Serialize, Deserialize)]
pub struct ButtonConfig {
    /// 按钮文本
    pub text: String,
    /// 按钮类型 (语法糖，优先级低于 color + variant)
    pub button_type: ButtonType,
    /// 按钮颜色 (新系统，优先级高于 button_type)
    pub color: Option<ComponentColor>,
    /// 按钮变体 (新系统，优先级高于 button_type)
    pub variant: Option<ButtonVariant>,
    /// 按钮形状
    pub shape: ButtonShape,
    /// 按钮尺寸
    pub size: Size,
    /// 禁用状态
    pub disabled: bool,
    /// 加载状态
    pub loading: bool,
    /// 幽灵按钮（背景透明）
    pub ghost: bool,
    /// 按钮ID
    pub id: String,
    /// 图标（支持 Unicode、SVG 路径、图片路径）
    pub icon: Option<crate::core::icon::IconType>,
    /// 图标位置
    pub icon_position: IconPosition,
    /// 块级按钮（宽度100%）
    pub block: bool,
    /// 危险确认
    pub danger_confirm: Option<String>,
    /// 自定义类名
    pub class_name: Option<String>,
    /// 自定义样式
    pub style: Option<ButtonStyle>,
    /// 点击回调
    #[serde(skip)]
    pub on_click: Option<Box<dyn Fn()>>,
    /// 双击回调
    #[serde(skip)]
    pub on_double_click: Option<Box<dyn Fn()>>,
    /// 鼠标进入回调
    #[serde(skip)]
    pub on_mouse_enter: Option<Box<dyn Fn()>>,
    /// 鼠标离开回调
    #[serde(skip)]
    pub on_mouse_leave: Option<Box<dyn Fn()>>,
    /// 聚焦回调
    #[serde(skip)]
    pub on_focus: Option<Box<dyn Fn()>>,
    /// 失焦回调
    #[serde(skip)]
    pub on_blur: Option<Box<dyn Fn()>>,
}

impl ButtonConfig {
    /// 获取最终的 Color + Variant 组合
    /// 优先使用显式设置的 color/variant，否则从 button_type 推导
    /// 如果 danger 为 true，则覆盖颜色为 Error
    pub fn get_color_variant(&self) -> (ComponentColor, ButtonVariant) {
        let (default_color, default_variant) = self.button_type.to_color_variant();
        let color = self.color.unwrap_or(default_color);
        let variant = self.variant.unwrap_or(default_variant);

        (color, variant)
    }
}

impl std::fmt::Debug for ButtonConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ButtonConfig")
            .field("text", &self.text)
            .field("button_type", &self.button_type)
            .field("color", &self.color)
            .field("variant", &self.variant)
            .field("shape", &self.shape)
            .field("size", &self.size)
            .field("disabled", &self.disabled)
            .field("loading", &self.loading)
            .field("ghost", &self.ghost)
            .field("id", &self.id)
            .field("icon", &self.icon)
            .field("icon_position", &self.icon_position)
            .field("block", &self.block)
            .field("danger_confirm", &self.danger_confirm)
            .field("class_name", &self.class_name)
            .field("style", &self.style)
            .finish()
    }
}

impl Clone for ButtonConfig {
    fn clone(&self) -> Self {
        Self {
            text: self.text.clone(),
            button_type: self.button_type,
            color: self.color,
            variant: self.variant,
            shape: self.shape,
            size: self.size,
            disabled: self.disabled,
            loading: self.loading,
            ghost: self.ghost,
            id: self.id.clone(),
            icon: self.icon.clone(),
            icon_position: self.icon_position,
            block: self.block,
            danger_confirm: self.danger_confirm.clone(),
            class_name: self.class_name.clone(),
            style: self.style,
            on_click: None,
            on_double_click: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            on_focus: None,
            on_blur: None,
        }
    }
}

impl Default for ButtonConfig {
    fn default() -> Self {
        Self {
            text: "按钮".to_string(),
            button_type: ButtonType::Default,
            color: None,
            variant: None,
            shape: ButtonShape::Default,
            size: Size::Middle,
            disabled: false,
            loading: false,
            ghost: false,
            id: String::new(),
            icon: None,
            icon_position: IconPosition::Left,
            block: false,
            danger_confirm: None,
            class_name: None,
            style: None,
            on_click: None,
            on_double_click: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            on_focus: None,
            on_blur: None,
        }
    }
}
