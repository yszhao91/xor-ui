//! 溢出导航、附加内容、添加按钮与纵向标签绘制。
use super::*;

impl Tabs {
    pub(super) fn render_overflow_controls(
        &self,
        ctx: &mut UIRenderContext,
        metrics: HorizontalOverflowMetrics,
    ) {
        if !metrics.overflow {
            return;
        }

        let can_scroll_left = self.scroll_offset < -0.5;
        let can_scroll_right = self.scroll_offset > metrics.min_scroll + 0.5;
        for (rect, icon, enabled) in [
            (
                metrics.left_control,
                SemanticIcon::ChevronLeft,
                can_scroll_left,
            ),
            (
                metrics.right_control,
                SemanticIcon::ChevronRight,
                can_scroll_right,
            ),
        ] {
            ctx.fill_rounded_rect(
                rect,
                rect.width,
                rect.height,
                0.0,
                ctx.theme.colors.bg_container,
            );
            let icon_size = 14.0;
            let icon_color = if enabled {
                ctx.theme.colors.text_secondary
            } else {
                ctx.theme.colors.text_disabled
            };
            let _ = ctx.draw_semantic_icon(
                icon,
                Point::new(
                    rect.x + (rect.width - icon_size) / 2.0,
                    rect.y + (rect.height - icon_size) / 2.0,
                ),
                icon_size,
                icon_color,
            );
        }

        ctx.draw_line(
            Point::new(metrics.left_control.right(), metrics.left_control.y + 8.0),
            Point::new(
                metrics.left_control.right(),
                metrics.left_control.bottom() - 8.0,
            ),
            1.0,
            ctx.theme.colors.border_secondary,
        );
        ctx.draw_line(
            Point::new(metrics.right_control.x, metrics.right_control.y + 8.0),
            Point::new(
                metrics.right_control.x,
                metrics.right_control.bottom() - 8.0,
            ),
            1.0,
            ctx.theme.colors.border_secondary,
        );
    }

    pub(super) fn render_extra_content(
        &self,
        ctx: &mut UIRenderContext,
        tab_bar_y: f32,
        tab_bar_height: f32,
        font_size: f32,
    ) {
        if let Some(extra) = &self.config.tab_bar_extra_content {
            let text_color = self.theme.item_color;

            match extra {
                TabBarExtraContent::Single(content) => {
                    let x = self.size.0 - 16.0;
                    ctx.draw_text(
                        content,
                        Point::new(x, tab_bar_y + tab_bar_height / 2.0),
                        TextAlign::Right,
                        TextBaseline::Middle,
                        text_color,
                        font_size,
                    );
                }
                TabBarExtraContent::Both { left, right } => {
                    if let Some(left_content) = left {
                        ctx.draw_text(
                            left_content,
                            Point::new(16.0, tab_bar_y + tab_bar_height / 2.0),
                            TextAlign::Left,
                            TextBaseline::Middle,
                            text_color,
                            font_size,
                        );
                    }
                    if let Some(right_content) = right {
                        let x = self.size.0 - 16.0;
                        ctx.draw_text(
                            right_content,
                            Point::new(x, tab_bar_y + tab_bar_height / 2.0),
                            TextAlign::Right,
                            TextBaseline::Middle,
                            text_color,
                            font_size,
                        );
                    }
                }
            }
        }
    }

    pub(super) fn render_add_button(&self, ctx: &mut UIRenderContext, x: f32, y: f32, height: f32) {
        let add_size = 20.0;
        let add_y = y + (height - add_size) / 2.0;
        let border_color = ctx.theme.colors.border;
        let text_color = self.theme.item_color;

        // 绘制添加按钮背景
        ctx.fill_rounded_rect(
            Rect {
                x,
                y: add_y,
                width: add_size,
                height: add_size,
            },
            add_size,
            add_size,
            2.0,
            [0.0, 0.0, 0.0, 0.04],
        );

        // 绘制边框
        ctx.stroke_rounded_rect(
            Rect {
                x,
                y: add_y,
                width: add_size,
                height: add_size,
            },
            2.0,
            1.0,
            border_color,
            None,
        );

        // 绘制加号图标
        let icon_text = self.config.add_icon.as_deref().unwrap_or("+");
        ctx.draw_text(
            icon_text,
            Point::new(x + add_size / 2.0, add_y + add_size / 2.0),
            TextAlign::Center,
            TextBaseline::Middle,
            text_color,
            14.0,
        );
    }

    pub(super) fn render_vertical(&mut self, ctx: &mut UIRenderContext) {
        // 简化的垂直渲染
        let tab_bar_width = self.get_tab_bar_height();
        let tab_bar_x = match self.config.tab_placement {
            TabPlacement::Start => 0.0,
            TabPlacement::End => self.size.0 - tab_bar_width,
            _ => 0.0,
        };

        let bg_container = ctx.theme.colors.bg_container;

        ctx.fill_rounded_rect(
            Rect {
                x: tab_bar_x,
                y: 0.0,
                width: tab_bar_width,
                height: self.size.1,
            },
            tab_bar_width,
            self.size.1,
            0.0,
            bg_container,
        );
    }
}
