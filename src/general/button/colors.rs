//! Color/Variant的唯一按钮取色；实心文字按原主题语义与实际背景对比处理。
use super::{ButtonState, ButtonVariant};
use crate::core::{
    Theme,
    color_type::{ComponentColor, SemanticColor},
};
/// 获取按钮背景色 (基于 Color + Variant)
pub fn get_button_bg_color(
    color: ComponentColor,
    variant: ButtonVariant,
    state: &ButtonState,
    disabled: bool,
    theme: &Theme,
) -> [f32; 4] {
    if disabled {
        return match variant {
            ButtonVariant::Solid => theme.colors.component,
            ButtonVariant::Filled => theme.colors.component,
            _ => theme.colors.bg_container,
        };
    }

    match variant {
        ButtonVariant::Solid => match state {
            ButtonState::Hover => color.get_hover(theme),
            ButtonState::Active | ButtonState::Pressed => color.get_active(theme),
            _ => color.get_primary(theme),
        },
        ButtonVariant::Outlined | ButtonVariant::Dashed => {
            // 描边和虚线按钮：容器背景色
            theme.colors.bg_container
        }
        ButtonVariant::Filled => {
            match state {
                ButtonState::Hover => {
                    let bg = color.get_bg(theme);
                    // Hover 时稍微加深
                    [bg[0] * 0.9, bg[1] * 0.9, bg[2] * 0.9, bg[3]]
                }
                ButtonState::Active | ButtonState::Pressed => {
                    let bg = color.get_bg(theme);
                    // Active 时更深
                    [bg[0] * 0.8, bg[1] * 0.8, bg[2] * 0.8, bg[3]]
                }
                _ => color.get_bg(theme),
            }
        }
        ButtonVariant::Text => match state {
            ButtonState::Hover => theme.colors.component_hover,
            ButtonState::Active | ButtonState::Pressed => theme.colors.component_active,
            _ => [0.0, 0.0, 0.0, 0.0],
        },
        ButtonVariant::Link => {
            // 链接按钮：完全透明
            [0.0, 0.0, 0.0, 0.0]
        }
    }
}

/// 获取按钮边框色 (基于 Color + Variant)
pub fn get_button_border_color(
    color: ComponentColor,
    variant: ButtonVariant,
    state: &ButtonState,
    disabled: bool,
    theme: &Theme,
) -> [f32; 4] {
    if disabled {
        return theme.colors.border_disabled;
    }

    match variant {
        ButtonVariant::Solid => {
            // Solid 按钮：边框与背景同色
            get_button_bg_color(color, variant, state, disabled, theme)
        }
        ButtonVariant::Outlined | ButtonVariant::Dashed => match state {
            ButtonState::Hover => color.get_hover(theme),
            ButtonState::Active | ButtonState::Pressed => color.get_active(theme),
            _ => color.get_border(theme),
        },
        ButtonVariant::Filled | ButtonVariant::Text | ButtonVariant::Link => {
            // 无边框
            [0.0, 0.0, 0.0, 0.0]
        }
    }
}

/// 获取按钮文字色 (基于 Color + Variant)
pub fn get_button_text_color(
    color: ComponentColor,
    variant: ButtonVariant,
    state: &ButtonState,
    disabled: bool,
    theme: &Theme,
) -> [f32; 4] {
    if disabled {
        return theme.colors.text_disabled;
    }

    match variant {
        ButtonVariant::Solid => solid_text(color, state, theme),
        ButtonVariant::Outlined | ButtonVariant::Dashed => match state {
            ButtonState::Hover => color.get_hover(theme),
            ButtonState::Active | ButtonState::Pressed => color.get_active(theme),
            _ => color.get_primary(theme),
        },
        ButtonVariant::Filled => {
            // Filled 按钮：使用主色调
            color.get_primary(theme)
        }
        ButtonVariant::Text => {
            // Text 按钮：主文字色
            theme.colors.text_primary
        }
        ButtonVariant::Link => {
            // Link 按钮：使用颜色
            match state {
                ButtonState::Hover => color.get_hover(theme),
                ButtonState::Active | ButtonState::Pressed => color.get_active(theme),
                _ => color.get_primary(theme),
            }
        }
    }
}

fn solid_text(color: ComponentColor, state: &ButtonState, theme: &Theme) -> [f32; 4] {
    let preferred = match color {
        ComponentColor::Semantic(SemanticColor::Primary) => return theme.colors.text_on_primary,
        ComponentColor::Semantic(SemanticColor::Success) => theme.colors.text_on_success,
        ComponentColor::Semantic(SemanticColor::Warning) => theme.colors.text_on_warning,
        ComponentColor::Semantic(SemanticColor::Error) => theme.colors.text_on_error,
        ComponentColor::Semantic(SemanticColor::Info) => theme.colors.text_on_info,
        ComponentColor::Semantic(SemanticColor::Default) => theme.colors.bg_container,
        ComponentColor::Preset(_) => theme.colors.white,
    };
    let background = get_button_bg_color(color, ButtonVariant::Solid, state, false, theme);
    if contrast(preferred, background) >= 4.5 {
        return preferred;
    }
    // 其他语义及预设色不能借用Primary字色；按本状态实际底色选择原黑/白前景。
    if contrast(theme.colors.black, background) >= contrast(theme.colors.white, background) {
        theme.colors.black
    } else {
        theme.colors.white
    }
}

pub(super) fn contrast(a: [f32; 4], b: [f32; 4]) -> f32 {
    let luminance = |c: [f32; 4]| {
        let linear = |v: f32| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        linear(c[0]) * 0.2126 + linear(c[1]) * 0.7152 + linear(c[2]) * 0.0722
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
