//! 原所有者的palette职责；复用同一模型和执行合同。
use super::*;

/// Ant Design 颜色系统
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorPalette {
    // 主色
    pub primary: [f32; 4],
    pub primary_hover: [f32; 4],
    pub primary_active: [f32; 4],
    pub primary_disabled: [f32; 4],
    pub primary_outline: [f32; 4],
    pub primary_bg: [f32; 4],
    pub primary_bg_hover: [f32; 4],
    pub primary_light: [f32; 4],
    pub primary_dark: [f32; 4],

    // 成功色
    pub success: [f32; 4],
    pub success_hover: [f32; 4],
    pub success_active: [f32; 4],
    pub success_disabled: [f32; 4],
    pub success_bg: [f32; 4],
    pub success_bg_hover: [f32; 4],
    pub success_border: [f32; 4],

    // 警告色
    pub warning: [f32; 4],
    pub warning_hover: [f32; 4],
    pub warning_active: [f32; 4],
    pub warning_disabled: [f32; 4],
    pub warning_bg: [f32; 4],
    pub warning_bg_hover: [f32; 4],
    pub warning_border: [f32; 4],

    // 错误色
    pub error: [f32; 4],
    pub error_hover: [f32; 4],
    pub error_active: [f32; 4],
    pub error_disabled: [f32; 4],
    pub error_bg: [f32; 4],
    pub error_bg_hover: [f32; 4],
    pub error_border: [f32; 4],

    // 信息色
    pub info: [f32; 4],
    pub info_hover: [f32; 4],
    pub info_active: [f32; 4],
    pub info_disabled: [f32; 4],
    pub info_bg: [f32; 4],
    pub info_bg_hover: [f32; 4],
    pub info_border: [f32; 4],

    // 中性色
    pub white: [f32; 4],
    pub black: [f32; 4],
    pub transparent: [f32; 4],

    // 文本色
    pub text_primary: [f32; 4],
    pub text_secondary: [f32; 4],
    pub text_tertiary: [f32; 4],
    pub text_quaternary: [f32; 4],
    pub text_disabled: [f32; 4],
    pub text_on_primary: [f32; 4],
    pub text_on_success: [f32; 4],
    pub text_on_warning: [f32; 4],
    pub text_on_error: [f32; 4],
    pub text_on_info: [f32; 4],

    // 背景色
    pub bg_base: [f32; 4],
    pub bg_container: [f32; 4],
    pub bg_elevated: [f32; 4],
    pub bg_layout: [f32; 4],
    pub bg_spotlight: [f32; 4],
    pub bg_mask: [f32; 4],
    pub bg_card: [f32; 4],
    pub bg_popover: [f32; 4],
    pub bg_dialog: [f32; 4],

    // 边框色
    pub border: [f32; 4],
    pub border_primary: [f32; 4],
    pub border_secondary: [f32; 4],
    pub border_secondary_structured: [f32; 4],
    pub border_disabled: [f32; 4],
    pub border_primary_width: f32,

    // 阴影
    pub shadow: [f32; 4],
    pub shadow_2: [f32; 4],
    pub shadow_3: [f32; 4],

    // 组件色
    pub component: [f32; 4],
    pub component_hover: [f32; 4],
    pub component_active: [f32; 4],

    // 预设颜色 - Pink
    pub pink: [f32; 4],
    pub pink_hover: [f32; 4],
    pub pink_active: [f32; 4],
    pub pink_bg: [f32; 4],
    pub pink_border: [f32; 4],

    // 预设颜色 - Purple
    pub purple: [f32; 4],
    pub purple_hover: [f32; 4],
    pub purple_active: [f32; 4],
    pub purple_bg: [f32; 4],
    pub purple_border: [f32; 4],

    // 预设颜色 - Cyan
    pub cyan: [f32; 4],
    pub cyan_hover: [f32; 4],
    pub cyan_active: [f32; 4],
    pub cyan_bg: [f32; 4],
    pub cyan_border: [f32; 4],

    // 预设颜色 - Green
    pub green: [f32; 4],
    pub green_hover: [f32; 4],
    pub green_active: [f32; 4],
    pub green_bg: [f32; 4],
    pub green_border: [f32; 4],

    // 预设颜色 - Magenta
    pub magenta: [f32; 4],
    pub magenta_hover: [f32; 4],
    pub magenta_active: [f32; 4],
    pub magenta_bg: [f32; 4],
    pub magenta_border: [f32; 4],

    // 预设颜色 - Red
    pub red: [f32; 4],
    pub red_hover: [f32; 4],
    pub red_active: [f32; 4],
    pub red_bg: [f32; 4],
    pub red_border: [f32; 4],

    // 预设颜色 - Volcano
    pub volcano: [f32; 4],
    pub volcano_hover: [f32; 4],
    pub volcano_active: [f32; 4],
    pub volcano_bg: [f32; 4],
    pub volcano_border: [f32; 4],

    // 预设颜色 - Orange
    pub orange: [f32; 4],
    pub orange_hover: [f32; 4],
    pub orange_active: [f32; 4],
    pub orange_bg: [f32; 4],
    pub orange_border: [f32; 4],

    // 预设颜色 - Gold
    pub gold: [f32; 4],
    pub gold_hover: [f32; 4],
    pub gold_active: [f32; 4],
    pub gold_bg: [f32; 4],
    pub gold_border: [f32; 4],

    // 预设颜色 - Lime
    pub lime: [f32; 4],
    pub lime_hover: [f32; 4],
    pub lime_active: [f32; 4],
    pub lime_bg: [f32; 4],
    pub lime_border: [f32; 4],

    // 预设颜色 - Geekblue
    pub geekblue: [f32; 4],
    pub geekblue_hover: [f32; 4],
    pub geekblue_active: [f32; 4],
    pub geekblue_bg: [f32; 4],
    pub geekblue_border: [f32; 4],
}
