//! 菜单主题令牌。
use super::*;

impl Menu {
    pub(super) fn colors(&self, context_theme: &Theme) -> MenuColors {
        let theme = match self.config.theme {
            MenuTheme::Auto => context_theme.clone(),
            MenuTheme::Light => Theme::light(),
            MenuTheme::Dark => Theme::dark(),
        };
        MenuColors {
            item_text: theme.colors.text_primary,
            active_text: theme.colors.primary,
            disabled_text: theme.colors.text_disabled,
            hover_bg: theme.colors.component_hover,
            active_bg: theme.colors.component_active,
            border: theme.colors.border,
        }
    }
}

pub(super) struct MenuColors {
    pub(super) item_text: [f32; 4],
    pub(super) active_text: [f32; 4],
    pub(super) disabled_text: [f32; 4],
    pub(super) hover_bg: [f32; 4],
    pub(super) active_bg: [f32; 4],
    pub(super) border: [f32; 4],
}
