//! Table 表头、行与分页呈现。
use super::*;
impl Table {
    pub(super) fn render_table(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let bounds = self.local_bounds();
        let header = self.header_rect();
        let body = self.body_rect();

        ctx.fill_rounded_rect(
            bounds,
            bounds.width,
            bounds.height,
            8.0,
            theme.colors.bg_container,
        );
        if self.config.bordered {
            ctx.stroke_rounded_rect(bounds, 8.0, 1.0, theme.colors.border_secondary, None);
        }

        ctx.fill_rounded_rect(
            header,
            header.width,
            header.height,
            8.0,
            theme.colors.bg_elevated,
        );
        ctx.fill_rounded_rect(
            Rect::new(0.0, header.bottom() - 1.0, self.width, 1.0),
            self.width,
            1.0,
            0.0,
            theme.colors.border_secondary,
        );

        let columns = self.effective_columns();
        let widths = self.column_widths();
        let font_size = self.font_size();
        let mut x = 0.0;
        for (index, column) in columns.iter().enumerate() {
            let width = widths.get(index).copied().unwrap_or(80.0);
            let rect = Rect::new(x, 0.0, width, header.height);
            if index > 0 && self.config.bordered {
                ctx.fill_rounded_rect(
                    Rect::new(rect.x, rect.y, 1.0, rect.height),
                    1.0,
                    rect.height,
                    0.0,
                    theme.colors.border_secondary,
                );
            }
            ctx.draw_text(
                &column.title,
                Point::new(rect.x + CELL_PADDING_X, rect.y + rect.height / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                theme.colors.text_primary,
                font_size,
            );
            self.render_sort_icon(ctx, &column.key, rect, theme.colors.text_secondary);
            x += width;
        }

        ctx.push_clip(Rect::new(body.x, body.y, self.body_width(), body.height));
        if self.rows.is_empty() {
            ctx.fill_rounded_rect(body, body.width, body.height, 0.0, theme.colors.bg_layout);
            ctx.draw_text(
                "No data",
                Point::new(body.width / 2.0, body.y + body.height / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                13.0,
            );
        } else {
            for layout in self.row_layouts() {
                if layout.row_rect.y > body.bottom()
                    || layout.expanded_rect.unwrap_or(layout.row_rect).bottom() < body.y
                {
                    continue;
                }
                let Some(row) = self.rows.get(layout.row_index) else {
                    continue;
                };
                let hovered = self.hovered_row_key.as_deref() == Some(row.key.as_str());
                let pressed = self.pressed_row_key.as_deref() == Some(row.key.as_str());
                let selected = self.is_selected(row);
                let row_bg = if row.disabled {
                    theme.colors.bg_layout
                } else if pressed {
                    theme.colors.primary_bg_hover
                } else if selected {
                    theme.colors.primary_bg
                } else if hovered {
                    theme.colors.component_hover
                } else {
                    theme.colors.bg_container
                };
                ctx.fill_rounded_rect(
                    layout.row_rect,
                    layout.row_rect.width,
                    layout.row_rect.height,
                    0.0,
                    row_bg,
                );

                let mut cell_x = 0.0;
                for (column_index, column) in columns.iter().enumerate() {
                    let width = widths.get(column_index).copied().unwrap_or(80.0);
                    let rect = Rect::new(cell_x, layout.row_rect.y, width, layout.row_rect.height);
                    if column_index > 0 && self.config.bordered {
                        ctx.fill_rounded_rect(
                            Rect::new(rect.x, rect.y, 1.0, rect.height),
                            1.0,
                            rect.height,
                            0.0,
                            theme.colors.border_secondary,
                        );
                    }

                    let mut text_x = rect.x + CELL_PADDING_X;
                    if column_index == 0 && row.expand_content.is_some() {
                        let expand_rect = self.expand_rect_for_row(layout.row_rect);
                        let icon = if self.is_expanded(row) {
                            SemanticIcon::ChevronDown
                        } else {
                            SemanticIcon::ChevronRight
                        };
                        let _ = ctx.draw_semantic_icon(
                            icon,
                            Point::new(expand_rect.x, expand_rect.y),
                            EXPAND_ICON_SIZE,
                            if row.disabled {
                                theme.colors.text_disabled
                            } else {
                                theme.colors.text_secondary
                            },
                        );
                        text_x += EXPAND_ICON_SIZE + 6.0;
                    }

                    let color = if row.disabled {
                        theme.colors.text_disabled
                    } else {
                        theme.colors.text_primary
                    };
                    ctx.draw_text(
                        row.value_for_column(&column.key, column_index),
                        Point::new(text_x, rect.y + rect.height / 2.0),
                        TextAlign::Left,
                        TextBaseline::Middle,
                        color,
                        font_size,
                    );
                    cell_x += width;
                }

                ctx.fill_rounded_rect(
                    Rect::new(0.0, layout.row_rect.bottom() - 1.0, self.width, 1.0),
                    self.width,
                    1.0,
                    0.0,
                    theme.colors.border_secondary,
                );

                if let (Some(expanded), Some(content)) = (layout.expanded_rect, &row.expand_content)
                {
                    ctx.fill_rounded_rect(
                        expanded,
                        expanded.width,
                        expanded.height,
                        0.0,
                        theme.colors.bg_layout,
                    );
                    ctx.draw_text(
                        content,
                        Point::new(
                            expanded.x + CELL_PADDING_X + EXPAND_ICON_SIZE + 6.0,
                            expanded.y + expanded.height / 2.0,
                        ),
                        TextAlign::Left,
                        TextBaseline::Middle,
                        theme.colors.text_secondary,
                        12.0,
                    );
                    ctx.fill_rounded_rect(
                        Rect::new(expanded.x, expanded.bottom() - 1.0, expanded.width, 1.0),
                        expanded.width,
                        1.0,
                        0.0,
                        theme.colors.border_secondary,
                    );
                }
            }
        }

        ctx.pop_clip();
        if let Some(pagination) = &self.pagination {
            let footer = self.footer_rect();
            let page_count = self.page_count();
            ctx.fill_rounded_rect(
                footer,
                footer.width,
                footer.height,
                0.0,
                theme.colors.bg_container,
            );
            ctx.fill_rounded_rect(
                Rect::new(0.0, footer.y, self.width, 1.0),
                self.width,
                1.0,
                0.0,
                theme.colors.border_secondary,
            );

            let text = format!("{} / {}", pagination.current.min(page_count), page_count);
            ctx.draw_text(
                &text,
                Point::new(self.width - 48.0, footer.y + footer.height / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                12.0,
            );

            for (rect, icon, enabled) in [
                (
                    self.prev_rect(),
                    SemanticIcon::ChevronLeft,
                    pagination.current > 1,
                ),
                (
                    self.next_rect(),
                    SemanticIcon::ChevronRight,
                    pagination.current < page_count,
                ),
            ] {
                let bg = if enabled {
                    theme.colors.bg_elevated
                } else {
                    theme.colors.bg_layout
                };
                let color = if enabled {
                    theme.colors.text_primary
                } else {
                    theme.colors.text_disabled
                };
                ctx.fill_rounded_rect(rect, rect.width, rect.height, 4.0, bg);
                ctx.stroke_rounded_rect(rect, 4.0, 1.0, theme.colors.border_secondary, None);
                let _ = ctx.draw_semantic_icon(
                    icon,
                    Point::new(rect.x + 6.0, rect.y + 6.0),
                    12.0,
                    color,
                );
            }
        }
    }
}
