//! painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl Checkbox {
    pub(super) fn render_local_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let box_rect = self.box_rect();

        let (bg_color, border_color, mark_color) = if self.config.disabled {
            (
                theme.colors.bg_elevated,
                theme.colors.border,
                theme.colors.text_disabled,
            )
        } else if self.config.checked || self.config.indeterminate {
            (
                theme.colors.primary,
                theme.colors.primary,
                [1.0, 1.0, 1.0, 1.0],
            )
        } else if self.state == CheckboxState::Hover {
            (
                theme.colors.bg_container,
                theme.colors.primary_hover,
                [1.0, 1.0, 1.0, 1.0],
            )
        } else {
            (
                theme.colors.bg_container,
                theme.colors.border,
                [1.0, 1.0, 1.0, 1.0],
            )
        };

        ctx.fill_rounded_rect(
            box_rect,
            box_rect.width,
            box_rect.height,
            theme.border_radius.xs,
            bg_color,
        );
        ctx.stroke_rounded_rect(box_rect, theme.border_radius.xs, 1.0, border_color, None);

        if self.config.checked {
            self.render_checkmark(ctx, box_rect, mark_color);
        } else if self.config.indeterminate {
            self.render_indeterminate(ctx, box_rect, mark_color);
        }

        if !self.config.label.is_empty() {
            let text_color = if self.config.disabled {
                theme.colors.text_disabled
            } else {
                theme.colors.text_primary
            };
            ctx.draw_text(
                &self.config.label,
                Point::new(CHECKBOX_SIZE + LABEL_GAP, self.size.1 / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                text_color,
                FONT_SIZE,
            );
        }
    }

    pub(super) fn render_checkmark(
        &self,
        ctx: &mut UIRenderContext,
        box_rect: Rect,
        color: [f32; 4],
    ) {
        if ctx.is_rect_clipped(box_rect) {
            return;
        }

        let cx = box_rect.x + box_rect.width / 2.0;
        let cy = box_rect.y + box_rect.height / 2.0;
        let scale = 0.72;

        ctx.draw_line(
            Point::new(cx - 4.6 * scale, cy - 0.2 * scale),
            Point::new(cx - 1.2 * scale, cy + 3.4 * scale),
            2.0,
            color,
        );
        ctx.draw_line(
            Point::new(cx - 1.2 * scale, cy + 3.4 * scale),
            Point::new(cx + 5.0 * scale, cy - 4.4 * scale),
            2.0,
            color,
        );
    }

    pub(super) fn render_indeterminate(
        &self,
        ctx: &mut UIRenderContext,
        box_rect: Rect,
        color: [f32; 4],
    ) {
        let mark = Rect::new(
            box_rect.x + 4.0,
            box_rect.y + 7.0,
            box_rect.width - 8.0,
            2.0,
        );
        ctx.fill_rounded_rect(mark, mark.width, mark.height, 1.0, color);
    }
}
