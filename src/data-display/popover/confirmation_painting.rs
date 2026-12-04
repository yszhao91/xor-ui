//! confirmation_painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl Popconfirm {
    pub(super) fn render_trigger(&self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let rect = self.trigger_rect();
        let active = self.open || self.trigger_hovered || self.trigger_pressed;
        let bg = if active {
            theme.colors.component_hover
        } else {
            theme.colors.bg_container
        };
        ctx.fill_rounded_rect(rect, rect.width, rect.height, 4.0, bg);
        ctx.stroke_rounded_rect(
            rect,
            4.0,
            1.0,
            if self.open {
                theme.colors.primary
            } else {
                theme.colors.border
            },
            None,
        );
        ctx.draw_text(
            &self.label,
            Point::new(rect.width / 2.0, rect.height / 2.0),
            TextAlign::Center,
            TextBaseline::Middle,
            if self.open {
                theme.colors.primary
            } else {
                theme.colors.text_primary
            },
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

        let _ = ctx.draw_semantic_icon(
            SemanticIcon::Warning,
            Point::new(popup.x + PADDING_X, popup.y + PADDING_Y + 1.0),
            16.0,
            [0.98, 0.68, 0.08, 1.0],
        );
        ctx.draw_text_overlay(
            &self.title,
            Point::new(popup.x + PADDING_X + 24.0, popup.y + PADDING_Y),
            TextAlign::Left,
            TextBaseline::Top,
            theme.colors.text_primary,
            13.0,
        );

        for (rect, label, primary) in [
            (self.cancel_rect(), self.cancel_text.as_str(), false),
            (self.ok_rect(), self.ok_text.as_str(), true),
        ] {
            let bg = if primary {
                theme.colors.primary
            } else {
                theme.colors.bg_container
            };
            let text = if primary {
                [1.0, 1.0, 1.0, 1.0]
            } else {
                theme.colors.text_primary
            };
            ctx.fill_rounded_rect(rect, rect.width, rect.height, 4.0, bg);
            ctx.stroke_rounded_rect(
                rect,
                4.0,
                1.0,
                if primary {
                    theme.colors.primary
                } else {
                    theme.colors.border
                },
                None,
            );
            ctx.draw_text_overlay(
                label,
                Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                text,
                12.0,
            );
        }
    }
}
