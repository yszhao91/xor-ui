//! 提示框触发面和高层气泡绘制。
use super::*;

impl Tooltip {
    pub(super) fn render_trigger(&self, ctx: &mut UIRenderContext) {
        let theme = &ctx.theme;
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
        ctx.push_clip(rect);
        ctx.draw_text(
            &self.label,
            Point::new(rect.width / 2.0, rect.height / 2.0),
            TextAlign::Center,
            TextBaseline::Middle,
            text,
            13.0,
        );
        ctx.pop_clip();
    }

    pub(super) fn render_popup(&self, ctx: &mut UIRenderContext) {
        if !self.open {
            return;
        }

        let (popup, placement) = self.resolved_popup();
        if self.multiline.is_some() && (popup.width <= 0. || popup.height <= 0.) {
            return;
        }
        // 提示是独立可读表面，原弹层颜色不得透出下层SVG/文字。
        let mut bg = ctx.theme.colors.bg_popover;
        bg[3] = 1.0;
        let border = ctx.theme.colors.border;
        ctx.fill_rounded_rect(popup, popup.width, popup.height, 6.0, bg);
        ctx.stroke_rounded_rect(popup, 6.0, 1.0, border, None);
        if let Some(triangle) = self.arrow_triangle(popup, placement) {
            // 先画正文再以不透明三角覆盖原基边；仅描两条斜边，内部不留封口线。
            ctx.fill_colored_mesh(&triangle.map(|point| (point, bg)), &[0, 1, 2]);
            let size = self.arrow_rect(popup).width;
            if size.is_finite()
                && size > 0.0
                && triangle
                    .iter()
                    .all(|point| point.x.is_finite() && point.y.is_finite())
            {
                // 同一等腰箭头沿基边中心内缩；小窗口把边宽有界变细，不能反转内三角。
                // f64仅作三点插值的中间量，避免有限f32坐标相加先溢出。
                let ratio = (5.0_f64.sqrt() / f64::from(size)).min(0.5);
                let center_x = (f64::from(triangle[1].x) + f64::from(triangle[2].x)) * 0.5;
                let center_y = (f64::from(triangle[1].y) + f64::from(triangle[2].y)) * 0.5;
                let inner = triangle.map(|point| {
                    Point::new(
                        (f64::from(point.x) * (1.0 - ratio) + center_x * ratio) as f32,
                        (f64::from(point.y) * (1.0 - ratio) + center_y * ratio) as f32,
                    )
                });
                let vertices = [
                    triangle[0],
                    triangle[1],
                    triangle[2],
                    inner[0],
                    inner[1],
                    inner[2],
                ];
                // 只填AB/AC的内部边带，不画基边，也不让居中描线越过原箭头AABB。
                ctx.fill_colored_mesh(
                    &vertices.map(|point| (point, border)),
                    &[0, 1, 4, 0, 4, 3, 0, 3, 5, 0, 5, 2],
                );
            }
        }
        if self
            .multiline_layout
            .as_ref()
            .is_some_and(|layout| !layout.single)
        {
            self.render_multiline_title(ctx, popup);
        } else {
            self.render_single_line_title(ctx, popup);
        }
    }

    pub(super) fn render_single_line_title(&self, ctx: &mut UIRenderContext, popup: Rect) {
        let content = Rect::new(
            popup.x + TOOLTIP_PADDING_X,
            popup.y,
            (popup.width - TOOLTIP_PADDING_X * 2.0).max(0.0),
            popup.height,
        );
        let title = crate::core::text_fit::fit_text(
            ctx,
            &self.config.title,
            content.width,
            TOOLTIP_FONT_SIZE,
        );
        ctx.push_clip(content);
        ctx.draw_text_overlay(
            &title,
            Point::new(popup.x + popup.width / 2.0, popup.y + popup.height / 2.0),
            TextAlign::Center,
            TextBaseline::Middle,
            ctx.theme.colors.text_primary,
            TOOLTIP_FONT_SIZE,
        );
        ctx.pop_clip();
    }
}
