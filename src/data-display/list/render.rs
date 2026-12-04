//! List 行呈现。
use super::*;
impl List {
    pub(super) fn render_rows(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let bounds = self.local_bounds();

        if self.config.bordered || self.items.is_empty() {
            ctx.fill_rounded_rect(
                bounds,
                bounds.width,
                bounds.height,
                8.0,
                theme.colors.bg_container,
            );
            ctx.stroke_rounded_rect(bounds, 8.0, 1.0, theme.colors.border_secondary, None);
        }

        if self.items.is_empty() {
            ctx.draw_text(
                "No data",
                Point::new(bounds.width / 2.0, bounds.height / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                13.0,
            );
            return;
        }

        let row_height = self.row_height();
        for (index, item) in self.items.iter().enumerate() {
            let y = index as f32 * row_height - self.scroll_offset;
            if y + row_height < 0.0 || y > bounds.height {
                continue;
            }
            let row = Rect::new(0.0, y, self.width, row_height);
            let hovered = self.hovered_key.as_deref() == Some(item.key.as_str());
            let selected = self.selected_key.as_deref() == Some(item.key.as_str());

            if selected {
                ctx.fill_rounded_rect(row, row.width, row.height, 0.0, theme.colors.primary_bg);
            } else if hovered && !item.disabled {
                ctx.fill_rounded_rect(
                    row,
                    row.width,
                    row.height,
                    0.0,
                    theme.colors.component_hover,
                );
            } else if self.config.bordered {
                ctx.fill_rounded_rect(row, row.width, row.height, 0.0, theme.colors.bg_container);
            }

            if index + 1 < self.items.len() {
                ctx.fill_rounded_rect(
                    Rect::new(
                        PADDING_X,
                        y + row_height - 1.0,
                        self.width - PADDING_X * 2.0,
                        1.0,
                    ),
                    self.width - PADDING_X * 2.0,
                    1.0,
                    0.0,
                    theme.colors.border_secondary,
                );
            }

            let mut text_x = PADDING_X;
            if let Some(meta) = &item.meta {
                if let Some(avatar) = &meta.avatar {
                    let avatar_rect = Rect::new(
                        PADDING_X,
                        y + (row_height - AVATAR_SIZE) / 2.0,
                        AVATAR_SIZE,
                        AVATAR_SIZE,
                    );
                    ctx.fill_rounded_rect(
                        avatar_rect,
                        AVATAR_SIZE,
                        AVATAR_SIZE,
                        AVATAR_SIZE / 2.0,
                        if item.disabled {
                            theme.colors.primary_disabled
                        } else {
                            theme.colors.primary
                        },
                    );
                    let initial = avatar
                        .chars()
                        .next()
                        .unwrap_or('?')
                        .to_string()
                        .to_uppercase();
                    ctx.draw_text(
                        &initial,
                        Point::new(
                            avatar_rect.x + AVATAR_SIZE / 2.0,
                            avatar_rect.y + AVATAR_SIZE / 2.0,
                        ),
                        TextAlign::Center,
                        TextBaseline::Middle,
                        theme.colors.text_on_primary,
                        12.0,
                    );
                    text_x += AVATAR_SIZE + AVATAR_GAP;
                }

                let title_color = if item.disabled {
                    theme.colors.text_disabled
                } else {
                    theme.colors.text_primary
                };
                ctx.draw_text(
                    &meta.title,
                    Point::new(text_x, y + row_height * 0.32),
                    TextAlign::Left,
                    TextBaseline::Middle,
                    title_color,
                    14.0,
                );
                if let Some(description) = &meta.description {
                    ctx.draw_text(
                        description,
                        Point::new(text_x, y + row_height * 0.68),
                        TextAlign::Left,
                        TextBaseline::Middle,
                        theme.colors.text_secondary,
                        12.0,
                    );
                }
            } else {
                let color = if item.disabled {
                    theme.colors.text_disabled
                } else {
                    theme.colors.text_primary
                };
                ctx.draw_text(
                    &item.content,
                    Point::new(text_x, y + row_height / 2.0),
                    TextAlign::Left,
                    TextBaseline::Middle,
                    color,
                    14.0,
                );
            }
        }
    }
}
