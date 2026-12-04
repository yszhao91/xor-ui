//! 工作台表面和文字角色，所有消费者由同一主题映射。
use xor_ui::Theme;

#[derive(Debug, Clone, Copy)]
pub(in crate::editor::workbench) struct EditorColors {
    pub root: [f32; 4],
    pub menu_bar: [f32; 4],
    pub toolbar: [f32; 4],
    pub status_bar: [f32; 4],
    pub surface: [f32; 4],
    pub muted_surface: [f32; 4],
    pub hover_surface: [f32; 4],
    pub active_surface: [f32; 4],
    pub border: [f32; 4],
    pub text: [f32; 4],
    pub muted_text: [f32; 4],
    pub subtle_text: [f32; 4],
    pub accent: [f32; 4],
    pub warning: [f32; 4],
}

pub(in crate::editor::workbench) fn editor_colors(theme: &Theme) -> EditorColors {
    let colors = &theme.colors;
    EditorColors {
        root: colors.bg_layout,
        menu_bar: colors.component,
        toolbar: colors.bg_elevated,
        status_bar: colors.component,
        surface: colors.bg_container,
        muted_surface: colors.component,
        hover_surface: colors.component_hover,
        active_surface: colors.primary_bg,
        border: colors.border_secondary_structured,
        text: colors.text_primary,
        muted_text: colors.text_secondary,
        subtle_text: colors.text_tertiary,
        accent: colors.primary,
        warning: colors.warning,
    }
}
