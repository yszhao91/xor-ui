//! popover_painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl Popover {
    pub(super) fn render_trigger(&self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let rect = self.trigger_rect();
        let active = self.open || self.trigger_hovered || self.trigger_pressed;
        let bg = if active {
            theme.colors.component_hover
        } else {
            theme.colors.bg_container
        };
        let border = if self.open {
            theme.colors.primary
        } else {
            theme.colors.border
        };
        let text = if self.open {
            theme.colors.primary
        } else {
            theme.colors.text_primary
        };

        ctx.fill_rounded_rect(rect, rect.width, rect.height, 4.0, bg);
        ctx.stroke_rounded_rect(rect, 4.0, 1.0, border, None);
        ctx.draw_text(
            &self.label,
            Point::new(rect.width / 2.0, rect.height / 2.0),
            TextAlign::Center,
            TextBaseline::Middle,
            text,
            13.0,
        );
    }

    pub(super) fn render_popup(&self, ctx: &mut UIRenderContext) {
        if !self.open {
            return;
        }

        let theme = current_theme();
        let popup = self.popup_rect();
        let arrow = self.arrow_rect(popup);
        ctx.fill_rounded_rect(
            arrow,
            arrow.width,
            arrow.height,
            2.0,
            theme.colors.bg_container,
        );
        ctx.fill_rounded_rect(
            popup,
            popup.width,
            popup.height,
            8.0,
            theme.colors.bg_container,
        );
        ctx.stroke_rounded_rect(popup, 8.0, 1.0, theme.colors.border_secondary, None);

        let mut content_y = popup.y + PADDING_Y;
        if let Some(title) = &self.config.title
            && !title.is_empty()
        {
            ctx.draw_text_overlay(
                title,
                Point::new(popup.x + PADDING_X, popup.y + TITLE_HEIGHT / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                theme.colors.text_primary,
                14.0,
            );
            ctx.fill_rounded_rect(
                Rect::new(popup.x, popup.y + TITLE_HEIGHT - 1.0, popup.width, 1.0),
                popup.width,
                1.0,
                0.0,
                theme.colors.border_secondary,
            );
            content_y = popup.y + TITLE_HEIGHT + PADDING_Y;
        }

        for (line_index, line) in self.config.content.lines().enumerate() {
            ctx.draw_text_overlay(
                line,
                Point::new(popup.x + PADDING_X, content_y + line_index as f32 * 18.0),
                TextAlign::Left,
                TextBaseline::Top,
                theme.colors.text_secondary,
                13.0,
            );
        }
    }
}
