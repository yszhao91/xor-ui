//! 原所有者的colors职责；复用同一模型和执行合同。
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TagColor {
    #[default]
    Default,
    Success,
    Processing,
    Error,
    Warning,
    Magenta,
    Red,
    Volcano,
    Orange,
    Gold,
    Lime,
    Green,
    Cyan,
    Blue,
    Geekblue,
    Purple,
}

impl TagColor {
    pub fn get_bg_color(&self, theme: &Theme) -> [f32; 4] {
        match self {
            TagColor::Default => theme.colors.component,
            TagColor::Success => theme.colors.success_bg,
            TagColor::Processing => theme.colors.primary_bg,
            TagColor::Error => theme.colors.error_bg,
            TagColor::Warning => theme.colors.warning_bg,
            TagColor::Magenta => hex_to_rgba("#fff0f6"),
            TagColor::Red => theme.colors.error_bg,
            TagColor::Volcano => hex_to_rgba("#fff2e8"),
            TagColor::Orange => theme.colors.warning_bg,
            TagColor::Gold => hex_to_rgba("#fffbe6"),
            TagColor::Lime => hex_to_rgba("#fcffe6"),
            TagColor::Green => theme.colors.success_bg,
            TagColor::Cyan => hex_to_rgba("#e6fffb"),
            TagColor::Blue => theme.colors.primary_bg,
            TagColor::Geekblue => hex_to_rgba("#f0f5ff"),
            TagColor::Purple => hex_to_rgba("#f9f0ff"),
        }
    }

    pub fn get_border_color(&self, theme: &Theme) -> [f32; 4] {
        match self {
            TagColor::Default => theme.colors.border,
            TagColor::Success => theme.colors.success,
            TagColor::Processing => theme.colors.primary,
            TagColor::Error => theme.colors.error,
            TagColor::Warning => theme.colors.warning,
            TagColor::Magenta => hex_to_rgba("#ffadd2"),
            TagColor::Red => theme.colors.error,
            TagColor::Volcano => hex_to_rgba("#ffbb96"),
            TagColor::Orange => theme.colors.warning,
            TagColor::Gold => hex_to_rgba("#ffe58f"),
            TagColor::Lime => hex_to_rgba("#eaff8f"),
            TagColor::Green => theme.colors.success,
            TagColor::Cyan => hex_to_rgba("#87e8de"),
            TagColor::Blue => theme.colors.primary,
            TagColor::Geekblue => hex_to_rgba("#adc6ff"),
            TagColor::Purple => hex_to_rgba("#d3adf7"),
        }
    }

    pub fn get_text_color(&self, theme: &Theme) -> [f32; 4] {
        match self {
            TagColor::Default => theme.colors.text_secondary,
            TagColor::Success => theme.colors.success,
            TagColor::Processing => theme.colors.primary,
            TagColor::Error => theme.colors.error,
            TagColor::Warning => theme.colors.warning,
            TagColor::Magenta => hex_to_rgba("#c41d7f"),
            TagColor::Red => theme.colors.error,
            TagColor::Volcano => hex_to_rgba("#d4380d"),
            TagColor::Orange => hex_to_rgba("#d46b08"),
            TagColor::Gold => hex_to_rgba("#d48806"),
            TagColor::Lime => hex_to_rgba("#7cb305"),
            TagColor::Green => theme.colors.success,
            TagColor::Cyan => hex_to_rgba("#08979c"),
            TagColor::Blue => theme.colors.primary,
            TagColor::Geekblue => hex_to_rgba("#2f54eb"),
            TagColor::Purple => hex_to_rgba("#722ed1"),
        }
    }
}

pub(super) fn hex_to_rgba(hex: &str) -> [f32; 4] {
    let hex = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f32 / 255.0;
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f32 / 255.0;
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f32 / 255.0;
    [r, g, b, 1.0]
}
