//! 编辑器主题：中性工作表面、清晰文字层级与克制的强调色。
use xor_ui::Theme;

mod palette;
mod roles;
pub use palette::{editor_dark_theme, editor_light_theme};
pub(super) use roles::editor_colors;

/// 默认主题保留浅色选择，用户设置仍可切换深色。
pub fn editor_theme() -> Theme {
    editor_light_theme()
}

#[cfg(test)]
mod tests;
