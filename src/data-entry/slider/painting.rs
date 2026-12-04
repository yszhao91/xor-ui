//! painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl Slider {
    pub(super) fn render_local_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let rail = self.get_rail_bounds();

        // 绘制轨道背景
        let rail_color = if self.config.disabled {
            [0.0, 0.0, 0.0, 0.04]
        } else {
            [0.0, 0.0, 0.0, 0.06]
        };

        ctx.fill_rounded_rect(rail, rail.width, rail.height, rail.height / 2.0, rail_color);

        // 绘制已填充轨道
        if self.is_range {
            if let Some((start, end)) = self.range_value {
                let start_pos = self.value_to_position(start);
                let end_pos = self.value_to_position(end);

                let track_rect = Rect {
                    x: rail.x + start_pos as f32 * rail.width,
                    y: rail.y,
                    width: (end_pos - start_pos) as f32 * rail.width,
                    height: rail.height,
                };

                let track_color = if self.config.disabled {
                    [0.75, 0.75, 0.75, 1.0]
                } else {
                    theme.colors.primary
                };

                ctx.fill_rounded_rect(
                    track_rect,
                    track_rect.width,
                    track_rect.height,
                    rail.height / 2.0,
                    track_color,
                );
            }
        } else {
            let value_pos = self.value_to_position(self.value);

            let track_rect = Rect {
                x: rail.x,
                y: rail.y,
                width: value_pos as f32 * rail.width,
                height: rail.height,
            };

            let track_color = if self.config.disabled {
                [0.75, 0.75, 0.75, 1.0]
            } else {
                theme.colors.primary
            };

            ctx.fill_rounded_rect(
                track_rect,
                track_rect.width,
                track_rect.height,
                rail.height / 2.0,
                track_color,
            );
        }

        // 绘制标记点
        for (mark_value, label) in &self.config.marks {
            let mark_val = *mark_value as f64;
            if mark_val >= self.config.min && mark_val <= self.config.max {
                let mark_pos = self.get_handle_position(mark_val);
                let dot_size = 4.0;

                ctx.fill_rounded_rect(
                    Rect::new(
                        mark_pos.x - dot_size / 2.0,
                        mark_pos.y - dot_size / 2.0,
                        dot_size,
                        dot_size,
                    ),
                    dot_size,
                    dot_size,
                    dot_size / 2.0,
                    theme.colors.text_tertiary,
                );

                ctx.draw_text(
                    label,
                    Point::new(mark_pos.x, rail.y + rail.height + 12.0),
                    TextAlign::Center,
                    TextBaseline::Top,
                    theme.colors.text_secondary,
                    12.0,
                );
            }
        }

        // 绘制把手
        if self.is_range {
            if let Some((start, end)) = self.range_value {
                self.draw_handle(ctx, start, HandleIndex::Start);
                self.draw_handle(ctx, end, HandleIndex::End);
            }
        } else {
            self.draw_handle(ctx, self.value, HandleIndex::Single);
        }
    }

    pub(super) fn draw_handle(
        &self,
        ctx: &mut UIRenderContext,
        value: f64,
        handle_index: HandleIndex,
    ) {
        let theme = current_theme();
        let pos = self.get_handle_position(value);

        let is_dragging =
            matches!(self.drag_state, DragState::Dragging(idx) if idx == handle_index);
        let is_hovering = self.hover_handle == Some(handle_index);

        let handle_size = if is_hovering || is_dragging {
            14.0
        } else {
            10.0
        };

        // 绘制激活态外圈
        if is_dragging {
            let shadow_size = handle_size + 8.0;
            let mut shadow_color = theme.colors.primary;
            shadow_color[3] = 0.2;

            ctx.fill_rounded_rect(
                Rect::new(
                    pos.x - shadow_size / 2.0,
                    pos.y - shadow_size / 2.0,
                    shadow_size,
                    shadow_size,
                ),
                shadow_size,
                shadow_size,
                shadow_size / 2.0,
                shadow_color,
            );
        }

        // 绘制把手背景
        ctx.fill_rounded_rect(
            Rect::new(
                pos.x - handle_size / 2.0,
                pos.y - handle_size / 2.0,
                handle_size,
                handle_size,
            ),
            handle_size,
            handle_size,
            handle_size / 2.0,
            [1.0, 1.0, 1.0, 1.0],
        );

        // 绘制把手边框
        let border_color = if self.config.disabled {
            [0.75, 0.75, 0.75, 1.0]
        } else {
            theme.colors.primary
        };

        ctx.stroke_rounded_rect(
            Rect::new(
                pos.x - handle_size / 2.0,
                pos.y - handle_size / 2.0,
                handle_size,
                handle_size,
            ),
            handle_size / 2.0,
            2.0,
            border_color,
            None,
        );
    }
}
