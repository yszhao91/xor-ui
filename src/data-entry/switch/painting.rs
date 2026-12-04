//! painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl Switch {
    pub(super) fn render_local_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let width = self.size.0;
        let height = self.size.1;
        let radius = height / 2.0;

        // 计算颜色
        let bg_color = if self.config.disabled {
            if self.config.checked {
                theme.colors.border
            } else {
                theme.colors.component
            }
        } else if self.config.checked {
            match self.state {
                InteractionState::Hover => theme.colors.primary_hover,
                InteractionState::Active => theme.colors.primary_active,
                _ => theme.colors.primary,
            }
        } else {
            match self.state {
                InteractionState::Hover => theme.colors.text_tertiary,
                InteractionState::Active => theme.colors.text_secondary,
                _ => theme.colors.text_quaternary,
            }
        };

        // 使用本地坐标绘制轨道背景
        let local_bounds = Rect::new(0.0, 0.0, width, height);
        ctx.fill_rounded_rect(local_bounds, width, height, radius, bg_color);

        // 绘制把手
        let handle_size = self.config.size.switch_handle_size();
        let padding = self.config.size.switch_padding();
        let handle_travel = width - handle_size - 2.0 * padding;
        let handle_x = padding + handle_travel * self.animation_progress;
        let handle_y = padding;
        let handle_radius = handle_size / 2.0;

        let content_color = if self.config.disabled {
            theme.colors.text_disabled
        } else {
            theme.colors.text_on_primary
        };
        let (content_text, content_icon, start_x, end_x) = if self.config.checked {
            (
                self.config.checked_children.as_deref(),
                self.config.checked_icon,
                padding,
                handle_x,
            )
        } else {
            (
                self.config.unchecked_children.as_deref(),
                self.config.unchecked_icon,
                handle_x + handle_size,
                width - padding,
            )
        };
        let content_width = (end_x - start_x).max(0.0);
        if content_width >= 8.0 {
            let center_x = start_x + content_width / 2.0;
            let center_y = height / 2.0;
            if let Some(icon) = content_icon {
                let icon_size = (height - 8.0).max(8.0).min(content_width);
                let _ = ctx.draw_semantic_icon(
                    icon,
                    Point::new(center_x - icon_size / 2.0, center_y - icon_size / 2.0),
                    icon_size,
                    content_color,
                );
            } else if let Some(text) = content_text {
                let font_size = match self.config.size {
                    Size::Small => 10.0,
                    Size::Middle => 12.0,
                    Size::Large => 13.0,
                };
                ctx.draw_text(
                    text,
                    Point::new(center_x, center_y),
                    TextAlign::Center,
                    TextBaseline::Middle,
                    content_color,
                    font_size,
                );
            }
        }

        // 把手阴影
        ctx.fill_rounded_rect(
            Rect::new(handle_x + 1.0, handle_y + 1.0, handle_size, handle_size),
            handle_size,
            handle_size,
            handle_radius,
            [0.0, 0.0, 0.0, 0.15],
        );

        // 把手
        ctx.fill_rounded_rect(
            Rect::new(handle_x, handle_y, handle_size, handle_size),
            handle_size,
            handle_size,
            handle_radius,
            [1.0, 1.0, 1.0, 1.0],
        );
    }
}
