//! painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl Cascader {
    pub(super) fn render_control(&self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let control = self.control_bounds();
        let bg = if self.config.disabled {
            theme.colors.bg_elevated
        } else {
            theme.colors.bg_container
        };
        let border = match self.state {
            CascaderState::Focus => theme.colors.primary,
            CascaderState::Hover => theme.colors.primary_hover,
            CascaderState::Disabled => theme.colors.border_disabled,
            CascaderState::Normal => theme.colors.border,
        };

        ctx.fill_rounded_rect(control, control.width, control.height, 6.0, bg);
        ctx.stroke_rounded_rect(control, 6.0, 1.0, border, None);
        if matches!(self.state, CascaderState::Focus) && !self.config.disabled {
            ctx.stroke_rounded_rect(
                Rect::new(-2.0, -2.0, control.width + 4.0, control.height + 4.0),
                8.0,
                2.0,
                theme.colors.primary_outline,
                None,
            );
        }

        let display = self.display_text();
        let is_placeholder = self.selected_path.is_empty();
        ctx.draw_text(
            &display,
            Point::new(PADDING_X, control.height / 2.0),
            TextAlign::Left,
            TextBaseline::Middle,
            if self.config.disabled {
                theme.colors.text_disabled
            } else if is_placeholder {
                theme.colors.text_tertiary
            } else {
                theme.colors.text_primary
            },
            13.0,
        );

        if self.show_clear() {
            let clear = self.clear_rect();
            let hovered = self.hovered_target == Some(CascaderTarget::Clear);
            if hovered {
                ctx.fill_rounded_rect(
                    clear,
                    clear.width,
                    clear.height,
                    clear.width / 2.0,
                    theme.colors.component_hover,
                );
            }
            let _ = ctx.draw_semantic_icon(
                SemanticIcon::Close,
                Point::new(clear.x + 2.0, clear.y + 2.0),
                12.0,
                theme.colors.text_secondary,
            );
        } else {
            let icon = if self.is_open {
                SemanticIcon::ChevronUp
            } else {
                SemanticIcon::ChevronDown
            };
            let _ = ctx.draw_semantic_icon(
                icon,
                Point::new(
                    control.right() - PADDING_X - ICON_SIZE,
                    (control.height - ICON_SIZE) / 2.0,
                ),
                ICON_SIZE,
                if self.config.disabled {
                    theme.colors.text_disabled
                } else {
                    theme.colors.text_secondary
                },
            );
        }
    }

    pub(super) fn render_dropdown(&self, ctx: &mut UIRenderContext) {
        if !self.is_open {
            return;
        }
        let theme = current_theme();
        let dropdown = self.dropdown_bounds();
        ctx.fill_rounded_rect(
            dropdown,
            dropdown.width,
            dropdown.height,
            8.0,
            theme.colors.bg_elevated,
        );
        ctx.stroke_rounded_rect(dropdown, 8.0, 1.0, theme.colors.border_secondary, None);

        if self.config.options.is_empty() {
            ctx.fill_rounded_rect(
                Rect::new(
                    dropdown.x + 8.0,
                    dropdown.y + 8.0,
                    dropdown.width - 16.0,
                    36.0,
                ),
                dropdown.width - 16.0,
                36.0,
                6.0,
                theme.colors.bg_layout,
            );
            ctx.draw_text_overlay(
                "No options",
                Point::new(dropdown.x + PADDING_X, dropdown.y + OPTION_HEIGHT / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                13.0,
            );
            return;
        }

        let column_paths = self.column_paths();
        for (level, parent_path) in column_paths.iter().enumerate() {
            if level > 0 {
                let separator_x = level as f32 * COLUMN_WIDTH;
                ctx.fill_rounded_rect(
                    Rect::new(separator_x, dropdown.y, 1.0, dropdown.height),
                    1.0,
                    dropdown.height,
                    0.0,
                    theme.colors.border_secondary,
                );
            }

            let Some(options) = self.options_at_path(parent_path) else {
                continue;
            };
            for (index, option) in options.iter().take(MAX_VISIBLE_ROWS).enumerate() {
                let rect = self.option_rect(level, index);
                let path = self.option_path_for(level, index);
                let hovered = self.hovered_target == Some(CascaderTarget::Option { level, index });
                let pressed = self.pressed_target == Some(CascaderTarget::Option { level, index });
                let active = Self::is_path_prefix(&path, &self.active_path);
                let selected = self.selected_path == path;

                if pressed || hovered || active || selected {
                    ctx.fill_rounded_rect(
                        rect,
                        rect.width,
                        rect.height,
                        0.0,
                        if pressed {
                            theme.colors.primary_bg_hover
                        } else if hovered || selected {
                            theme.colors.primary_bg
                        } else {
                            theme.colors.bg_layout
                        },
                    );
                }

                let text_color = if option.disabled {
                    theme.colors.text_disabled
                } else if selected {
                    theme.colors.primary
                } else {
                    theme.colors.text_primary
                };
                ctx.draw_text_overlay(
                    &option.label,
                    Point::new(rect.x + PADDING_X, rect.y + OPTION_HEIGHT / 2.0),
                    TextAlign::Left,
                    TextBaseline::Middle,
                    text_color,
                    13.0,
                );

                if option
                    .children
                    .as_ref()
                    .is_some_and(|children| !children.is_empty())
                {
                    let _ = ctx.draw_semantic_icon(
                        SemanticIcon::ChevronRight,
                        Point::new(
                            rect.right() - PADDING_X - ICON_SIZE,
                            rect.y + (OPTION_HEIGHT - ICON_SIZE) / 2.0,
                        ),
                        ICON_SIZE,
                        if option.disabled {
                            theme.colors.text_disabled
                        } else {
                            theme.colors.text_secondary
                        },
                    );
                } else if selected {
                    let _ = ctx.draw_semantic_icon(
                        SemanticIcon::Confirm,
                        Point::new(
                            rect.right() - PADDING_X - ICON_SIZE,
                            rect.y + (OPTION_HEIGHT - ICON_SIZE) / 2.0,
                        ),
                        ICON_SIZE,
                        theme.colors.primary,
                    );
                }
            }
        }
    }
}
