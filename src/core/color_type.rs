use crate::core::theme::Theme;
use serde::{Deserialize, Serialize};

/// 语义化颜色类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SemanticColor {
    /// 默认颜色
    Default,
    /// 主色
    Primary,
    /// 成功色
    Success,
    /// 警告色
    Warning,
    /// 错误色
    Error,
    /// 信息色
    Info,
}

/// 预设颜色类型（Ant Design 色板）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PresetColor {
    /// 粉色
    Pink,
    /// 紫色
    Purple,
    /// 青色
    Cyan,
    /// 绿色
    Green,
    /// 品红
    Magenta,
    /// 红色
    Red,
    /// 火山色
    Volcano,
    /// 橙色
    Orange,
    /// 金色
    Gold,
    /// 青柠色
    Lime,
    /// 极客蓝
    Geekblue,
}

/// 组件颜色类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComponentColor {
    /// 语义化颜色
    Semantic(SemanticColor),
    /// 预设颜色
    Preset(PresetColor),
}

impl ComponentColor {
    /// 从 Theme 获取主色
    pub fn get_primary(&self, theme: &Theme) -> [f32; 4] {
        match self {
            ComponentColor::Semantic(s) => match s {
                SemanticColor::Default => theme.colors.text_primary,
                SemanticColor::Primary => theme.colors.primary,
                SemanticColor::Success => theme.colors.success,
                SemanticColor::Warning => theme.colors.warning,
                SemanticColor::Error => theme.colors.error,
                SemanticColor::Info => theme.colors.info,
            },
            ComponentColor::Preset(p) => match p {
                PresetColor::Pink => theme.colors.pink,
                PresetColor::Purple => theme.colors.purple,
                PresetColor::Cyan => theme.colors.cyan,
                PresetColor::Green => theme.colors.green,
                PresetColor::Magenta => theme.colors.magenta,
                PresetColor::Red => theme.colors.red,
                PresetColor::Volcano => theme.colors.volcano,
                PresetColor::Orange => theme.colors.orange,
                PresetColor::Gold => theme.colors.gold,
                PresetColor::Lime => theme.colors.lime,
                PresetColor::Geekblue => theme.colors.geekblue,
            },
        }
    }

    /// 从 Theme 获取 hover 色
    pub fn get_hover(&self, theme: &Theme) -> [f32; 4] {
        match self {
            ComponentColor::Semantic(s) => match s {
                SemanticColor::Default => theme.colors.component_hover,
                SemanticColor::Primary => theme.colors.primary_hover,
                SemanticColor::Success => theme.colors.success_hover,
                SemanticColor::Warning => theme.colors.warning_hover,
                SemanticColor::Error => theme.colors.error_hover,
                SemanticColor::Info => theme.colors.info_hover,
            },
            ComponentColor::Preset(p) => match p {
                PresetColor::Pink => theme.colors.pink_hover,
                PresetColor::Purple => theme.colors.purple_hover,
                PresetColor::Cyan => theme.colors.cyan_hover,
                PresetColor::Green => theme.colors.green_hover,
                PresetColor::Magenta => theme.colors.magenta_hover,
                PresetColor::Red => theme.colors.red_hover,
                PresetColor::Volcano => theme.colors.volcano_hover,
                PresetColor::Orange => theme.colors.orange_hover,
                PresetColor::Gold => theme.colors.gold_hover,
                PresetColor::Lime => theme.colors.lime_hover,
                PresetColor::Geekblue => theme.colors.geekblue_hover,
            },
        }
    }

    /// 从 Theme 获取 active 色
    pub fn get_active(&self, theme: &Theme) -> [f32; 4] {
        match self {
            ComponentColor::Semantic(s) => match s {
                SemanticColor::Default => theme.colors.component_active,
                SemanticColor::Primary => theme.colors.primary_active,
                SemanticColor::Success => theme.colors.success_active,
                SemanticColor::Warning => theme.colors.warning_active,
                SemanticColor::Error => theme.colors.error_active,
                SemanticColor::Info => theme.colors.info_active,
            },
            ComponentColor::Preset(p) => match p {
                PresetColor::Pink => theme.colors.pink_active,
                PresetColor::Purple => theme.colors.purple_active,
                PresetColor::Cyan => theme.colors.cyan_active,
                PresetColor::Green => theme.colors.green_active,
                PresetColor::Magenta => theme.colors.magenta_active,
                PresetColor::Red => theme.colors.red_active,
                PresetColor::Volcano => theme.colors.volcano_active,
                PresetColor::Orange => theme.colors.orange_active,
                PresetColor::Gold => theme.colors.gold_active,
                PresetColor::Lime => theme.colors.lime_active,
                PresetColor::Geekblue => theme.colors.geekblue_active,
            },
        }
    }

    /// 从 Theme 获取背景色
    pub fn get_bg(&self, theme: &Theme) -> [f32; 4] {
        match self {
            ComponentColor::Semantic(s) => match s {
                SemanticColor::Default => theme.colors.bg_container,
                SemanticColor::Primary => theme.colors.primary_bg,
                SemanticColor::Success => theme.colors.success_bg,
                SemanticColor::Warning => theme.colors.warning_bg,
                SemanticColor::Error => theme.colors.error_bg,
                SemanticColor::Info => theme.colors.info_bg,
            },
            ComponentColor::Preset(p) => match p {
                PresetColor::Pink => theme.colors.pink_bg,
                PresetColor::Purple => theme.colors.purple_bg,
                PresetColor::Cyan => theme.colors.cyan_bg,
                PresetColor::Green => theme.colors.green_bg,
                PresetColor::Magenta => theme.colors.magenta_bg,
                PresetColor::Red => theme.colors.red_bg,
                PresetColor::Volcano => theme.colors.volcano_bg,
                PresetColor::Orange => theme.colors.orange_bg,
                PresetColor::Gold => theme.colors.gold_bg,
                PresetColor::Lime => theme.colors.lime_bg,
                PresetColor::Geekblue => theme.colors.geekblue_bg,
            },
        }
    }

    /// 从 Theme 获取边框色
    pub fn get_border(&self, theme: &Theme) -> [f32; 4] {
        match self {
            ComponentColor::Semantic(s) => match s {
                SemanticColor::Default => theme.colors.border,
                SemanticColor::Primary => theme.colors.border_primary,
                SemanticColor::Success => theme.colors.success_border,
                SemanticColor::Warning => theme.colors.warning_border,
                SemanticColor::Error => theme.colors.error_border,
                SemanticColor::Info => theme.colors.info_border,
            },
            ComponentColor::Preset(p) => match p {
                PresetColor::Pink => theme.colors.pink_border,
                PresetColor::Purple => theme.colors.purple_border,
                PresetColor::Cyan => theme.colors.cyan_border,
                PresetColor::Green => theme.colors.green_border,
                PresetColor::Magenta => theme.colors.magenta_border,
                PresetColor::Red => theme.colors.red_border,
                PresetColor::Volcano => theme.colors.volcano_border,
                PresetColor::Orange => theme.colors.orange_border,
                PresetColor::Gold => theme.colors.gold_border,
                PresetColor::Lime => theme.colors.lime_border,
                PresetColor::Geekblue => theme.colors.geekblue_border,
            },
        }
    }
}

impl Default for ComponentColor {
    fn default() -> Self {
        Self::Semantic(SemanticColor::Default)
    }
}

// 便捷构造方法
impl ComponentColor {
    pub fn primary() -> Self {
        ComponentColor::Semantic(SemanticColor::Primary)
    }

    pub fn success() -> Self {
        ComponentColor::Semantic(SemanticColor::Success)
    }

    pub fn warning() -> Self {
        ComponentColor::Semantic(SemanticColor::Warning)
    }

    pub fn error() -> Self {
        ComponentColor::Semantic(SemanticColor::Error)
    }

    pub fn danger() -> Self {
        ComponentColor::Semantic(SemanticColor::Error)
    }

    pub fn info() -> Self {
        ComponentColor::Semantic(SemanticColor::Info)
    }

    pub fn pink() -> Self {
        ComponentColor::Preset(PresetColor::Pink)
    }

    pub fn purple() -> Self {
        ComponentColor::Preset(PresetColor::Purple)
    }

    pub fn cyan() -> Self {
        ComponentColor::Preset(PresetColor::Cyan)
    }

    pub fn green() -> Self {
        ComponentColor::Preset(PresetColor::Green)
    }

    pub fn magenta() -> Self {
        ComponentColor::Preset(PresetColor::Magenta)
    }

    pub fn red() -> Self {
        ComponentColor::Preset(PresetColor::Red)
    }

    pub fn volcano() -> Self {
        ComponentColor::Preset(PresetColor::Volcano)
    }

    pub fn orange() -> Self {
        ComponentColor::Preset(PresetColor::Orange)
    }

    pub fn gold() -> Self {
        ComponentColor::Preset(PresetColor::Gold)
    }

    pub fn lime() -> Self {
        ComponentColor::Preset(PresetColor::Lime)
    }

    pub fn geekblue() -> Self {
        ComponentColor::Preset(PresetColor::Geekblue)
    }
}
