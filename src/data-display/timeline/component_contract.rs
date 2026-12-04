//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Timeline {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.width, self.total_height())
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let bounds = self.local_bounds();
        let axis_x = self.axis_x();

        ctx.fill_rounded_rect(
            bounds,
            bounds.width,
            bounds.height,
            8.0,
            theme.colors.bg_container,
        );
        ctx.stroke_rounded_rect(bounds, 8.0, 1.0, theme.colors.border_secondary, None);

        let count = self.total_items();
        if count == 0 {
            ctx.draw_text(
                "No timeline items",
                Point::new(bounds.width / 2.0, bounds.height / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                13.0,
            );
            return;
        }

        let first_y = PADDING_Y + ITEM_HEIGHT / 2.0;
        let last_y = PADDING_Y + ITEM_HEIGHT * (count as f32 - 0.5);
        ctx.draw_line(
            Point::new(axis_x, first_y),
            Point::new(axis_x, last_y),
            2.0,
            theme.colors.border,
        );

        for (index, item) in self.items.iter().enumerate() {
            let y = PADDING_Y + ITEM_HEIGHT * index as f32 + ITEM_HEIGHT / 2.0;
            let dot_color = self.color_from_name(item.color.as_deref());
            ctx.fill_rounded_rect(
                Rect::new(
                    axis_x - DOT_SIZE / 2.0,
                    y - DOT_SIZE / 2.0,
                    DOT_SIZE,
                    DOT_SIZE,
                ),
                DOT_SIZE,
                DOT_SIZE,
                DOT_SIZE / 2.0,
                dot_color,
            );
            ctx.stroke_rounded_rect(
                Rect::new(axis_x - 6.0, y - 6.0, 12.0, 12.0),
                6.0,
                2.0,
                theme.colors.bg_container,
                None,
            );

            let side = self.item_side(index);
            let (text_x, align) = match side {
                TimelineSide::Right => (axis_x + 20.0, TextAlign::Left),
                TimelineSide::Left => (axis_x - 20.0, TextAlign::Right),
            };
            let label = item.label.as_deref().unwrap_or("Timeline item");
            ctx.draw_text(
                label,
                Point::new(text_x, y - 8.0),
                align,
                TextBaseline::Middle,
                theme.colors.text_primary,
                14.0,
            );
            if let Some(content) = &item.content {
                ctx.draw_text(
                    content,
                    Point::new(text_x, y + 12.0),
                    align,
                    TextBaseline::Middle,
                    theme.colors.text_secondary,
                    12.0,
                );
            }
        }

        if self.config.pending {
            let y = PADDING_Y + ITEM_HEIGHT * self.items.len() as f32 + ITEM_HEIGHT / 2.0;
            ctx.fill_rounded_rect(
                Rect::new(axis_x - 5.0, y - 5.0, 10.0, 10.0),
                10.0,
                10.0,
                5.0,
                theme.colors.bg_container,
            );
            ctx.stroke_rounded_rect(
                Rect::new(axis_x - 5.0, y - 5.0, 10.0, 10.0),
                5.0,
                2.0,
                theme.colors.primary,
                Some(vec![3.0, 2.0]),
            );
            ctx.draw_text(
                "Pending",
                Point::new(axis_x + 20.0, y),
                TextAlign::Left,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                13.0,
            );
        }
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        _event: &UiEvent,
    ) -> EventPropagation {
        EventPropagation::Continue
    }
}
