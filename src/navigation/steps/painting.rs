//! painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl Steps {
    pub(super) fn render_icon(
        &self,
        ctx: &mut UIRenderContext,
        layout: &StepLayout,
        status: StepsStatus,
    ) {
        let theme = current_theme();
        let disabled = self
            .steps
            .get(layout.index)
            .is_some_and(|step| step.disabled);
        let hovered = self.hovered_index == Some(layout.index) && !disabled;
        let pressed = self.pressed_index == Some(layout.index) && !disabled;

        let (bg, border, text) = if disabled {
            (
                theme.colors.bg_layout,
                theme.colors.border_secondary,
                theme.colors.text_disabled,
            )
        } else {
            match status {
                StepsStatus::Finish => (
                    theme.colors.primary_bg,
                    theme.colors.primary,
                    theme.colors.primary,
                ),
                StepsStatus::Process => (
                    theme.colors.primary,
                    theme.colors.primary,
                    [1.0, 1.0, 1.0, 1.0],
                ),
                StepsStatus::Error => (
                    [1.0, 0.95, 0.95, 1.0],
                    theme.colors.error,
                    theme.colors.error,
                ),
                StepsStatus::Wait => (
                    if hovered || pressed {
                        theme.colors.component_hover
                    } else {
                        theme.colors.bg_container
                    },
                    theme.colors.border_secondary,
                    theme.colors.text_secondary,
                ),
            }
        };

        ctx.fill_rounded_rect(layout.icon, ICON_SIZE, ICON_SIZE, ICON_RADIUS, bg);
        ctx.stroke_rounded_rect(layout.icon, ICON_RADIUS, 1.0, border, None);

        match status {
            StepsStatus::Finish if !disabled => {
                let _ = ctx.draw_semantic_icon(
                    SemanticIcon::Confirm,
                    Point::new(layout.icon.x + 7.0, layout.icon.y + 7.0),
                    12.0,
                    text,
                );
            }
            StepsStatus::Error if !disabled => {
                let _ = ctx.draw_semantic_icon(
                    SemanticIcon::Close,
                    Point::new(layout.icon.x + 7.0, layout.icon.y + 7.0),
                    12.0,
                    text,
                );
            }
            _ => ctx.draw_text(
                &(layout.index + 1).to_string(),
                Point::new(layout.icon.x + ICON_RADIUS, layout.icon.y + ICON_RADIUS),
                TextAlign::Center,
                TextBaseline::Middle,
                text,
                12.0,
            ),
        }
    }

    pub(super) fn render_connector(
        &self,
        ctx: &mut UIRenderContext,
        layout: &StepLayout,
        status: StepsStatus,
    ) {
        let Some(connector) = layout.connector else {
            return;
        };
        let theme = current_theme();
        let color = if matches!(status, StepsStatus::Finish) {
            theme.colors.primary
        } else {
            theme.colors.border_secondary
        };
        ctx.fill_rounded_rect(connector, connector.width, connector.height, 1.0, color);
    }
}
