//! 有界文字、状态强调与背景绘制，复用唯一几何合同。
use super::{StatusBar, StatusBarItemPlacement};
use crate::core::{Component, Rect, StyleProps, TextAlign, TextBaseline, UIRenderContext};
use crate::general::{StyledIcon, StyledSurface, StyledText};

impl StatusBar {
    pub(super) fn render_group(&self, ctx: &mut UIRenderContext, rects: &[(usize, Rect)]) {
        let item_padding = self.config.item_padding();
        let icon_size = self.config.icon_size();
        for (order, (index, rect)) in rects.iter().enumerate() {
            if order > 0 {
                let separator_x = rect.x - self.config.gap / 2.0;
                let separator_style = StyleProps::new()
                    .size(1.0, 12.0)
                    .background(self.config.separator_color)
                    .merge(self.config.separator_style);
                let separator_width = separator_style.width.unwrap_or(1.0).max(1.0);
                let separator_height = separator_style
                    .height
                    .unwrap_or(12.0)
                    .min(self.size.1)
                    .max(1.0);
                let mut separator = StyledSurface::from_rect(Rect::new(
                    separator_x,
                    (self.size.1 - separator_height) / 2.0,
                    separator_width,
                    separator_height,
                ))
                .style(separator_style.size(separator_width, separator_height));
                Component::render(&mut separator, ctx);
            }

            let Some(item) = self.items.get(*index) else {
                continue;
            };
            let is_hovered = self.hovered_key.as_deref() == Some(item.key.as_str());
            let is_pressed = self.pressed_key.as_deref() == Some(item.key.as_str());
            if item.clickable && (is_hovered || is_pressed) {
                let state_style = if is_pressed {
                    StyleProps::new()
                        .background(self.config.active_color)
                        .border_radius(4.0)
                        .merge(self.config.active_style)
                } else {
                    StyleProps::new()
                        .background(self.config.hover_color)
                        .border_radius(4.0)
                        .merge(self.config.hover_style)
                };
                let hover_height = state_style.height.unwrap_or(22.0).min(self.size.1).max(1.0);
                let hover_rect = Rect::new(
                    rect.x,
                    (self.size.1 - hover_height) / 2.0,
                    rect.width,
                    hover_height,
                );
                let mut hover_surface = StyledSurface::from_rect(hover_rect)
                    .style(state_style.size(hover_rect.width, hover_rect.height));
                Component::render(&mut hover_surface, ctx);
            }

            ctx.push_clip(*rect);
            let text_style = self.config.text_style_for_tone(item.tone);
            let color = text_style.text.color.unwrap_or(self.config.text_color);
            let mut text_x = rect.x + item_padding.left;
            if let Some(icon) = item.icon {
                let icon_y = rect.y + rect.height / 2.0 - icon_size / 2.0;
                let icon_style = StyleProps::new()
                    .size(icon_size, icon_size)
                    .color(color)
                    .merge(self.config.icon_style)
                    .size(icon_size, icon_size);
                let mut icon = StyledIcon::new(icon, icon_size)
                    .position(text_x, icon_y)
                    .style(icon_style);
                Component::render(&mut icon, ctx);
                text_x += icon_size + 4.0;
            }

            let content = Rect::new(
                text_x,
                rect.y,
                (rect.right() - item_padding.right - text_x).max(0.0),
                rect.height,
            );
            let size = text_style
                .text
                .font_size
                .unwrap_or(self.config.text_size)
                .max(1.0);
            let fitted =
                crate::core::text_fit::fit_text(ctx, &item.display_text(), content.width, size);
            ctx.push_clip(content);
            let mut text = StyledText::new(fitted)
                .position(text_x, rect.y + rect.height / 2.0)
                .align(TextAlign::Left)
                .baseline(TextBaseline::Middle)
                .style(text_style);
            Component::render(&mut text, ctx);
            ctx.pop_clip();
            ctx.pop_clip();
        }
    }

    pub(super) fn render_status_bar(&mut self, ctx: &mut UIRenderContext) {
        self.size = (
            self.config.resolved_width(self.size.0),
            self.config.resolved_height(),
        );

        // 与显式自定义字体的真实渲染所有者同步；后续事件命中采用同一度量。
        self.fonts = ctx.text_renderer.font_system.clone();
        ctx.push_clip(Rect::new(0.0, 0.0, self.size.0, self.size.1));
        if self.config.show_surface {
            let surface_style = StyleProps::new()
                .size(self.size.0, self.size.1)
                .background(self.config.background_color)
                .merge(self.config.style)
                .size(self.size.0, self.size.1);
            let mut surface =
                StyledSurface::from_rect(Rect::new(0.0, 0.0, self.size.0, self.size.1))
                    .style(surface_style);
            Component::render(&mut surface, ctx);

            let border_style = StyleProps::new()
                .size(self.size.0, 1.0)
                .background(self.config.border_color)
                .merge(self.config.border_style);
            let border_height = border_style.height.unwrap_or(1.0).max(1.0);
            let mut border =
                StyledSurface::from_rect(Rect::new(0.0, 0.0, self.size.0, border_height))
                    .style(border_style.size(self.size.0, border_height));
            Component::render(&mut border, ctx);
        }

        let left = self.group_rects(StatusBarItemPlacement::Left);
        let right = self.group_rects(StatusBarItemPlacement::Right);
        self.render_group(ctx, &left);
        self.render_group(ctx, &right);
        ctx.pop_clip();
    }
}
