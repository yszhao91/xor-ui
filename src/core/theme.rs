// core/theme.rs
// Ant Design 风格主题系统
// 完整实现所有 Ant Design 配色、字体、间距、阴影等

use super::renderer::Point;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============================================================================
// 颜色系统
// ============================================================================

/// 将十六进制颜色或 rgba() 格式转换为 RGBA
fn hex_to_rgba(color: &str) -> [f32; 4] {
    let color = color.trim();

    // 处理 rgba() 格式
    if color.starts_with("rgba(") && color.ends_with(')') {
        let inner = &color[5..color.len() - 1];
        let parts: Vec<&str> = inner.split(',').map(|s| s.trim()).collect();
        if parts.len() == 4 {
            let r = parts[0].parse::<f32>().unwrap_or(0.0) / 255.0;
            let g = parts[1].parse::<f32>().unwrap_or(0.0) / 255.0;
            let b = parts[2].parse::<f32>().unwrap_or(0.0) / 255.0;
            let a = parts[3].parse::<f32>().unwrap_or(1.0);
            return [r, g, b, a];
        }
    }

    // 处理 rgb() 格式
    if color.starts_with("rgb(") && color.ends_with(')') {
        let inner = &color[4..color.len() - 1];
        let parts: Vec<&str> = inner.split(',').map(|s| s.trim()).collect();
        if parts.len() == 3 {
            let r = parts[0].parse::<f32>().unwrap_or(0.0) / 255.0;
            let g = parts[1].parse::<f32>().unwrap_or(0.0) / 255.0;
            let b = parts[2].parse::<f32>().unwrap_or(0.0) / 255.0;
            return [r, g, b, 1.0];
        }
    }

    // 处理十六进制格式
    let hex = color.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f32 / 255.0;
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f32 / 255.0;
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f32 / 255.0;
    let a = if hex.len() == 8 {
        u8::from_str_radix(&hex[6..8], 16).unwrap_or(255) as f32 / 255.0
    } else {
        1.0
    };
    [r, g, b, a]
}

// ============================================================================
// 字体系统
// ============================================================================

// ============================================================================
// 间距系统
// ============================================================================

// ============================================================================
// 圆角系统
// ============================================================================

// ============================================================================
// 阴影系统
// ============================================================================

// ============================================================================
// 过渡动画
// ============================================================================

// ============================================================================
// Z-Index 层级
// ============================================================================

// ============================================================================
// 完整主题
// ============================================================================

/// Ant Design 完整主题配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub colors: ColorPalette,
    pub fonts: FontConfig,
    pub spacing: Spacing,
    pub border_radius: BorderRadius,
    pub shadows: ShadowConfig,
    pub motion: MotionConfig,
    pub component_size: ComponentSizeConfig,
    pub rtl: bool,
}

// ============================================================================
// 颜色辅助函数
// ============================================================================

#[cfg(test)]
mod palette_tests {
    use super::ColorPalette;

    #[test]
    fn semantic_text_tokens_are_opaque_for_predictable_gpu_contrast() {
        for palette in [ColorPalette::light(), ColorPalette::dark()] {
            for color in [
                palette.text_primary,
                palette.text_secondary,
                palette.text_tertiary,
                palette.text_quaternary,
                palette.text_disabled,
            ] {
                assert_eq!(color[3], 1.0);
            }
        }
    }

    #[test]
    fn light_text_hierarchy_has_clear_luminance_separation() {
        fn luminance(color: [f32; 4]) -> f32 {
            color[0] * 0.2126 + color[1] * 0.7152 + color[2] * 0.0722
        }

        let palette = ColorPalette::light();
        let primary = luminance(palette.text_primary);
        let secondary = luminance(palette.text_secondary);
        let tertiary = luminance(palette.text_tertiary);

        assert!(secondary - primary >= 0.10);
        assert!(tertiary - secondary >= 0.10);
    }
}

// ============================================================================
// 全局主题管理
// ============================================================================

use std::sync::RwLock;

thread_local! {
    static CURRENT_THEME: RwLock<Theme> = RwLock::new(Theme::light());
}

/// 获取当前主题
pub fn current_theme() -> Theme {
    CURRENT_THEME.with(|t| t.read().unwrap().clone())
}

/// 设置当前主题
pub fn set_theme(theme: Theme) {
    CURRENT_THEME.with(|t| {
        *t.write().unwrap() = theme;
    });
}

/// 重置主题
pub fn reset_theme() {
    set_theme(Theme::light());
}

// ============================================================================
// Additional type aliases and structures
// ============================================================================

/// Color alias
/// Display-referred sRGB red, green, blue, and linear alpha components.
///
/// The wgpu backend converts RGB to linear light exactly once before blending
/// into its sRGB render target. Components should not pre-linearize colors.
pub type Color = [f32; 4];

// ============================================================================
// Theme types
// ============================================================================

#[path = "theme/fonts.rs"]
mod fonts;
pub use fonts::FontConfig;
pub use fonts::FontFamily;
pub use fonts::FontSize;
pub use fonts::FontWeight;
pub use fonts::TextStyle;
#[path = "theme/spacing.rs"]
mod spacing;
pub use spacing::BorderRadius;
pub use spacing::MotionConfig;
pub use spacing::Spacing;
pub use spacing::ZIndex;
#[path = "theme/shadows.rs"]
mod shadows;
pub use shadows::BoxShadow;
pub use shadows::ShadowConfig;
#[path = "theme/sizing.rs"]
mod sizing;
pub use sizing::ComponentHeight;
pub use sizing::ComponentSizeConfig;
pub use sizing::ControlHeight;
pub use sizing::Size;
#[path = "theme/decoration.rs"]
mod decoration;
pub use decoration::CornerRadius;
pub use decoration::Cursor;
pub use decoration::FillType;
pub use decoration::Gradient;
pub use decoration::Splitter;
pub use decoration::SplitterState;
pub use decoration::TextAlign;
pub use decoration::TextBaseline;
pub use decoration::ThemePreset;
pub use decoration::ThemeType;
pub use decoration::Variant;

#[path = "theme/color_math.rs"]
mod color_math;
#[path = "theme/configuration.rs"]
mod configuration;
#[path = "theme/dark_palette.rs"]
mod dark_palette;
#[path = "theme/light_palette.rs"]
mod light_palette;

#[path = "theme/palette.rs"]
mod palette;
pub use palette::ColorPalette;
