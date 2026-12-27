//! 单个标签的状态、图标与关闭按钮绘制。
use super::*;

impl Tabs {
    pub(super) fn render_tab(
        &self,
        ctx: &mut UIRenderContext,
        tab: &Tab,
        rect: Rect,
        state: TabVisualState,
    ) {
        let Rect {
            x,
            y,
            width,
            height,
        } = rect;
        let TabVisualState {
            active: is_active,
            hovered: is_hovered,
            disabled: is_disabled,
            index: idx,
        } = state;
        let (padding_h, _padding_v) = self.get_tab_padding();
        let font_size = self.get_font_size();
        let border_color = ctx.theme.colors.border;

        // 根据标签类型渲染背景
        match self.config.tab_type {
            TabType::Line => {
                // Line 类型：只在 hover 时显示背景
                if is_hovered && !is_active && !is_disabled {
                    let hover_padding = 8.0;
                    ctx.fill_rounded_rect(
                        Rect {
                            x: x - hover_padding / 2.0,
                            y: y + 4.0,
                            width: width + hover_padding,
                            height: height - 8.0,
                        },
                        width + hover_padding,
                        height - 8.0,
                        4.0,
                        [0.0, 0.0, 0.0, 0.04],
                    );
                }
            }
            TabType::Card | TabType::EditableCard => {
                // Card 类型：始终显示背景和边框
                let card_y = y + self.theme.card_gutter;
                let card_height = height - self.theme.card_gutter * 2.0;
                let border_radius = 6.0;

                let bg_color = if is_active {
                    ctx.theme.colors.bg_container
                } else {
                    self.theme.card_bg
                };

                // 绘制卡片背景
                ctx.fill_rounded_rect(
                    Rect {
                        x,
                        y: card_y,
                        width,
                        height: card_height,
                    },
                    width,
                    card_height,
                    border_radius,
                    bg_color,
                );

                // 绘制边框（仅非激活状态）
                if !is_active {
                    ctx.stroke_rounded_rect(
                        Rect {
                            x,
                            y: card_y,
                            width,
                            height: card_height,
                        },
                        border_radius,
                        1.0,
                        border_color,
                        None,
                    );
                }

                // 激活状态：绘制底部白色遮罩（覆盖底部边框）
                if is_active && self.config.tab_placement == TabPlacement::Top {
                    ctx.fill_rounded_rect(
                        Rect {
                            x,
                            y: card_y + card_height - 2.0,
                            width,
                            height: 2.0,
                        },
                        width,
                        2.0,
                        0.0,
                        ctx.theme.colors.bg_container,
                    );
                }
            }
        }

        // 默认颜色跟随明暗主题；调用者显式覆盖的标签色仍然生效。
        let defaults = TabsTheme::default();
        let token = |value, default, fallback| if value == default { fallback } else { value };
        let text_color = if is_disabled {
            ctx.theme.colors.text_disabled
        } else if is_active {
            token(
                self.theme.item_selected_color,
                defaults.item_selected_color,
                ctx.theme.colors.primary,
            )
        } else if is_hovered {
            token(
                self.theme.item_hover_color,
                defaults.item_hover_color,
                ctx.theme.colors.primary,
            )
        } else {
            token(
                self.theme.item_color,
                defaults.item_color,
                ctx.theme.colors.text_primary,
            )
        };

        // 渲染标签内容
        let mut content_x = x + padding_h;

        // 渲染图标
        if let Some(icon) = &tab.icon {
            ctx.draw_text(
                icon,
                Point::new(content_x, y + height / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                text_color,
                font_size,
            );
            content_x += font_size + 8.0;
        }

        // 文字必须在本项和关闭按钮之前结束，缩略按字素边界处理。
        let closable = self.config.tab_type == TabType::EditableCard && tab.closable;
        let end = if closable {
            self.close_rect(rect).x - 6.
        } else {
            rect.right() - padding_h
        };
        let label = crate::core::text_fit::fit_text(ctx, &tab.label, end - content_x, font_size);
        ctx.draw_text(
            &label,
            Point::new(content_x, y + height / 2.0),
            TextAlign::Left,
            TextBaseline::Middle,
            text_color,
            font_size,
        );

        // 渲染关闭按钮（editable-card 模式）
        if closable {
            let Rect {
                x: close_x,
                y: close_y,
                width: close_size,
                ..
            } = self.close_rect(rect);
            let close_hovered = self.hovered_close == Some(idx);
            let close_bg = if close_hovered {
                [0.0, 0.0, 0.0, 0.15]
            } else {
                [0.0, 0.0, 0.0, 0.0]
            };

            // 关闭按钮背景
            ctx.fill_rounded_rect(
                Rect {
                    x: close_x,
                    y: close_y,
                    width: close_size,
                    height: close_size,
                },
                close_size,
                close_size,
                2.0,
                close_bg,
            );

            // 关闭图标
            if let Some(close_icon) = tab
                .close_icon
                .as_deref()
                .or(self.config.remove_icon.as_deref())
            {
                ctx.draw_text(
                    close_icon,
                    Point::new(close_x + close_size / 2.0, close_y + close_size / 2.0),
                    TextAlign::Center,
                    TextBaseline::Middle,
                    text_color,
                    12.0,
                );
            } else {
                let icon_size = 12.0;
                let _ = ctx.draw_semantic_icon(
                    SemanticIcon::Close,
                    Point::new(
                        close_x + (close_size - icon_size) / 2.0,
                        close_y + (close_size - icon_size) / 2.0,
                    ),
                    icon_size,
                    text_color,
                );
            }
        }
    }
}
