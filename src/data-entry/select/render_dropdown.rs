//! 原Select的render_dropdown职责；沿用唯一选择与弹层状态。
use super::*;

impl Select {
    pub(super) fn render_dropdown(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let font_size = self.config.size.select_font_size();
        let padding_x = self.config.size.select_padding_x();
        let dropdown_rect = self.dropdown_bounds();

        ctx.fill_rounded_rect(
            dropdown_rect,
            dropdown_rect.width,
            dropdown_rect.height,
            theme.border_radius.sm,
            theme.colors.bg_elevated,
        );
        ctx.stroke_rounded_rect(
            dropdown_rect,
            theme.border_radius.sm,
            1.0,
            theme.colors.border_secondary,
            None,
        );
        ctx.push_clip(dropdown_rect);

        if self.config.show_search {
            let search_rect = Rect::new(
                dropdown_rect.x + 8.0,
                dropdown_rect.y + 6.0,
                dropdown_rect.width - 16.0,
                SEARCH_ROW_HEIGHT - 12.0,
            );
            ctx.fill_rounded_rect(
                search_rect,
                search_rect.width,
                search_rect.height,
                theme.border_radius.xs,
                theme.colors.bg_container,
            );
            ctx.stroke_rounded_rect(
                search_rect,
                theme.border_radius.xs,
                1.0,
                theme.colors.border_secondary,
                None,
            );
            let search_label = if self.search_text.is_empty() {
                "搜索"
            } else {
                self.search_text.as_str()
            };
            let search_color = if self.search_text.is_empty() {
                theme.colors.text_tertiary
            } else {
                theme.colors.text_primary
            };
            ctx.push_clip(search_rect);
            let label = crate::core::text_fit::fit_text(
                ctx,
                search_label,
                (search_rect.width - 16.0).max(0.0),
                font_size,
            );
            ctx.draw_text_overlay(
                &label,
                Point::new(
                    search_rect.x + 8.0,
                    search_rect.y + search_rect.height / 2.0,
                ),
                TextAlign::Left,
                TextBaseline::Middle,
                search_color,
                font_size,
            );
            ctx.pop_clip();
        }

        let visible_indices = self.visible_option_indices();
        if visible_indices.is_empty() {
            ctx.draw_text_overlay(
                "无匹配结果",
                Point::new(
                    dropdown_rect.x + padding_x,
                    self.dropdown_y() + self.search_row_height() + OPTION_HEIGHT / 2.0,
                ),
                TextAlign::Left,
                TextBaseline::Middle,
                theme.colors.text_tertiary,
                font_size,
            );
            ctx.pop_clip();
            return;
        }

        for (option_index, item_rect) in self.visible_option_rects() {
            let Some(option) = self.config.options.get(option_index) else {
                continue;
            };
            let item_y = item_rect.y;
            let title_height = if option.description.is_some() {
                26.0
            } else {
                item_rect.height
            };
            let is_selected = self.selected_indices.contains(&option_index);
            let is_hovered = self.hovered_index == Some(option_index);

            let item_bg = if is_hovered {
                theme.colors.primary_bg
            } else if is_selected {
                theme.colors.primary_bg_hover
            } else {
                [0.0, 0.0, 0.0, 0.0]
            };
            if item_bg[3] > 0.0 {
                ctx.fill_rounded_rect(item_rect, item_rect.width, item_rect.height, 0.0, item_bg);
            }

            let text_color = if option.disabled {
                theme.colors.text_disabled
            } else if is_selected {
                theme.colors.primary
            } else {
                theme.colors.text_primary
            };
            let text_rect = Rect::new(
                item_rect.x + padding_x,
                item_y,
                (item_rect.width - padding_x * 2.0 - 24.0).max(0.0),
                title_height,
            );
            let label =
                crate::core::text_fit::fit_text(ctx, &option.label, text_rect.width, font_size);
            ctx.push_clip(text_rect);
            ctx.draw_text_overlay(
                &label,
                Point::new(text_rect.x, item_y + title_height / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                text_color,
                font_size,
            );
            ctx.pop_clip();

            if let Some(description) = &option.description {
                let bounds = Rect::new(
                    text_rect.x,
                    item_y + title_height,
                    text_rect.width,
                    (item_rect.height - title_height).max(0.0),
                );
                let text = crate::core::text_fit::fit_text(ctx, description, bounds.width, 12.0);
                ctx.push_clip(bounds);
                ctx.draw_text_overlay(
                    &text,
                    Point::new(bounds.x, bounds.y + bounds.height * 0.5),
                    TextAlign::Left,
                    TextBaseline::Middle,
                    if option.disabled {
                        theme.colors.text_disabled
                    } else {
                        theme.colors.text_secondary
                    },
                    12.0,
                );
                ctx.pop_clip();
            }

            if is_selected {
                let check_x = dropdown_rect.right() - padding_x - 18.0;
                let check_y = item_y + item_rect.height / 2.0;
                self.render_checkmark(ctx, check_x, check_y, theme.colors.primary);
            }
        }
        // 真实滚动范围提示；滑块由同一过滤数、容量与行偏移派生，不保存第二份状态。
        let filtered = self.filtered_option_indices();
        let total = filtered
            .iter()
            .map(|index| self.option_height(*index))
            .sum::<f32>();
        let available = self.options_viewport_height();
        if total > available && self.max_scroll_row() > 0 {
            let top = dropdown_rect.y + self.search_row_height();
            let thumb = (available * available / total).max(12.0).min(available);
            let prefix = |row: usize| {
                filtered
                    .iter()
                    .take(row)
                    .map(|index| self.option_height(*index))
                    .sum::<f32>()
            };
            let offset = (available - thumb) * prefix(self.effective_scroll_row())
                / prefix(self.max_scroll_row()).max(1.0);
            ctx.fill_rounded_rect(
                Rect::new(dropdown_rect.right() - 4.0, top + offset, 2.0, thumb),
                2.0,
                thumb,
                1.0,
                theme.colors.text_tertiary,
            );
        }
        ctx.pop_clip();
    }
}
