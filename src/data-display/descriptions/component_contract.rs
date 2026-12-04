//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Descriptions {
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
        Rect::new(0.0, 0.0, self.width, self.natural_height())
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let bounds = self.local_bounds();
        let title_height = self.title_height();
        let content_top = title_height;
        let content_height = self.content_height();
        let content_rect = Rect::new(0.0, content_top, bounds.width, content_height);

        ctx.fill_rounded_rect(
            bounds,
            bounds.width,
            bounds.height,
            8.0,
            theme.colors.bg_container,
        );

        if self.config.bordered || self.items.is_empty() {
            ctx.stroke_rounded_rect(bounds, 8.0, 1.0, theme.colors.border_secondary, None);
        }

        if !self.config.title.is_empty() {
            ctx.draw_text(
                &self.config.title,
                Point::new(CELL_PADDING_X, TITLE_HEIGHT / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                theme.colors.text_primary,
                15.0,
            );
            ctx.fill_rounded_rect(
                Rect::new(0.0, title_height - 1.0, bounds.width, 1.0),
                bounds.width,
                1.0,
                0.0,
                theme.colors.border_secondary,
            );
        }

        if self.items.is_empty() {
            ctx.fill_rounded_rect(
                content_rect,
                content_rect.width,
                content_rect.height,
                0.0,
                theme.colors.bg_layout,
            );
            ctx.draw_text(
                "No data",
                Point::new(bounds.width / 2.0, content_top + content_height / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                13.0,
            );
            return;
        }

        let columns = self.column_count();
        let unit_width = bounds.width / columns as f32;

        for (index, row, column) in self.item_cells() {
            let Some(item) = self.items.get(index) else {
                continue;
            };
            let span = item.span.clamp(1, columns);
            let cell_x = column as f32 * unit_width;
            let cell_y = content_top + row as f32 * ROW_HEIGHT;
            let cell_width = unit_width * span as f32;
            let label_width = Self::label_width(cell_width);
            let label_rect = Rect::new(cell_x, cell_y, label_width, ROW_HEIGHT);
            let content_rect = Rect::new(
                cell_x + label_width,
                cell_y,
                (cell_width - label_width).max(0.0),
                ROW_HEIGHT,
            );

            let label_bg = if self.config.bordered {
                theme.colors.bg_elevated
            } else {
                theme.colors.bg_layout
            };
            ctx.fill_rounded_rect(
                label_rect,
                label_rect.width,
                label_rect.height,
                0.0,
                label_bg,
            );
            ctx.fill_rounded_rect(
                content_rect,
                content_rect.width,
                content_rect.height,
                0.0,
                theme.colors.bg_container,
            );

            if self.config.bordered {
                ctx.fill_rounded_rect(
                    Rect::new(cell_x, cell_y + ROW_HEIGHT - 1.0, cell_width, 1.0),
                    cell_width,
                    1.0,
                    0.0,
                    theme.colors.border_secondary,
                );
                ctx.fill_rounded_rect(
                    Rect::new(cell_x + label_width - 1.0, cell_y, 1.0, ROW_HEIGHT),
                    1.0,
                    ROW_HEIGHT,
                    0.0,
                    theme.colors.border_secondary,
                );
                ctx.fill_rounded_rect(
                    Rect::new(cell_x + cell_width - 1.0, cell_y, 1.0, ROW_HEIGHT),
                    1.0,
                    ROW_HEIGHT,
                    0.0,
                    theme.colors.border_secondary,
                );
            }

            ctx.draw_text(
                &item.label,
                Point::new(
                    label_rect.x + CELL_PADDING_X,
                    label_rect.y + ROW_HEIGHT / 2.0,
                ),
                TextAlign::Left,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                13.0,
            );
            ctx.draw_text(
                &item.content,
                Point::new(
                    content_rect.x + CELL_PADDING_X,
                    content_rect.y + ROW_HEIGHT / 2.0,
                ),
                TextAlign::Left,
                TextBaseline::Middle,
                theme.colors.text_primary,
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
