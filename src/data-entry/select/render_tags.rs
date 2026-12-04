//! 原Select的render_tags职责；沿用唯一选择与弹层状态。
use super::*;

impl Select {
    pub(super) fn render_tags(
        &self,
        ctx: &mut UIRenderContext,
        start_x: f32,
        right_limit: f32,
        height: f32,
        font_size: f32,
    ) {
        let theme = current_theme();
        let mut x = start_x;
        let y = (height - TAG_HEIGHT) / 2.0;
        let mut hidden = 0usize;

        for index in &self.selected_indices {
            let Some(option) = self.config.options.get(*index) else {
                continue;
            };
            let text_width = ctx.measure_text(&option.label, font_size).min(120.0);
            let tag_width = text_width + TAG_PADDING_X * 2.0;
            if x + tag_width > right_limit {
                hidden += 1;
                continue;
            }

            let rect = Rect::new(x, y, tag_width, TAG_HEIGHT);
            ctx.fill_rounded_rect(
                rect,
                rect.width,
                rect.height,
                theme.border_radius.xs,
                theme.colors.bg_elevated,
            );
            ctx.stroke_rounded_rect(
                rect,
                theme.border_radius.xs,
                1.0,
                theme.colors.border_secondary,
                None,
            );
            let text_rect = Rect::new(x + TAG_PADDING_X, y, text_width, TAG_HEIGHT);
            let label = crate::core::text_fit::fit_text(ctx, &option.label, text_width, font_size);
            ctx.push_clip(text_rect);
            ctx.draw_text(
                &label,
                Point::new(x + TAG_PADDING_X, height / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                theme.colors.text_primary,
                font_size,
            );
            ctx.pop_clip();
            x += tag_width + TAG_GAP;
        }

        if hidden > 0 && x + 42.0 <= right_limit {
            let label = format!("+{}", hidden);
            let rect = Rect::new(x, y, 38.0, TAG_HEIGHT);
            ctx.fill_rounded_rect(
                rect,
                rect.width,
                rect.height,
                theme.border_radius.xs,
                theme.colors.bg_elevated,
            );
            let label = crate::core::text_fit::fit_text(ctx, &label, 22.0, font_size);
            ctx.push_clip(rect);
            ctx.draw_text(
                &label,
                Point::new(x + TAG_PADDING_X, height / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                font_size,
            );
            ctx.pop_clip();
        }
    }
}
