//! Input 的样式解析与绘制。

use super::*;

impl Input {
    /// 正文、装饰、清除命中及首帧指针度量共享同一显式内边距。
    pub(super) fn text_padding_x(&self) -> (f32, f32) {
        self.config
            .style
            .and_then(|style| style.padding)
            .map_or_else(
                || {
                    let padding = self.config.size.get_input_padding_x();
                    (padding, padding)
                },
                |padding| (padding.left.max(0.0), padding.right.max(0.0)),
            )
    }

    /// 绘制、裁剪和命中共享显式样式或当前布局高度。
    pub fn get_actual_height(&self) -> f32 {
        self.config
            .style
            .as_ref()
            .and_then(|s| s.height)
            .unwrap_or(self.size.1)
    }

    fn variant_style_defaults(&self, theme: &Theme, width: f32, height: f32) -> StyleProps {
        let (background, border_color, border_width) = match self.config.variant {
            InputVariant::Outlined => {
                let background = if self.config.disabled {
                    theme.colors.bg_elevated
                } else {
                    theme.colors.bg_container
                };
                let border = self.config.status.get_border_color(theme, &self.state);
                (background, border, 1.0)
            }
            InputVariant::Filled => {
                let background = if self.config.disabled {
                    theme.colors.bg_elevated
                } else {
                    let base = theme.colors.bg_elevated;
                    [base[0] * 0.98, base[1] * 0.98, base[2] * 0.98, 1.0]
                };
                let border = if self.focused || self.hovered {
                    self.config.status.get_border_color(theme, &self.state)
                } else {
                    [0.0, 0.0, 0.0, 0.0]
                };
                let border_width = if self.focused || self.hovered {
                    1.0
                } else {
                    0.0
                };
                (background, border, border_width)
            }
            InputVariant::Borderless => ([0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0], 0.0),
            InputVariant::Underlined => {
                let border = self.config.status.get_border_color(theme, &self.state);
                ([0.0, 0.0, 0.0, 0.0], border, 1.0)
            }
        };
        let radius = match self.config.variant {
            InputVariant::Underlined => 0.0,
            _ => theme.border_radius.sm,
        };
        let text_color = if self.config.disabled {
            theme.colors.text_disabled
        } else {
            theme.colors.text_primary
        };

        StyleProps::new()
            .size(width, height)
            .background(background)
            .border_color(border_color)
            .border_width(border_width)
            .border_radius(radius)
            .color(text_color)
            .placeholder_color(theme.colors.text_tertiary)
            .affix_color(theme.colors.text_secondary)
            .font_size(self.config.size.get_input_font_size())
    }

    fn resolved_style(&self, width: f32, height: f32) -> ResolvedInputStyle {
        let theme = current_theme();
        let surface = self
            .variant_style_defaults(&theme, width, height)
            .merge(self.config.style.unwrap_or_default())
            .size(width, height);
        let font_size = surface
            .text
            .font_size
            .unwrap_or_else(|| self.config.size.get_input_font_size());
        let placeholder_color = surface
            .text
            .placeholder_color
            .unwrap_or(theme.colors.text_tertiary);
        let affix_color = surface
            .text
            .affix_color
            .unwrap_or(theme.colors.text_secondary);
        let text_color = surface.text.color.unwrap_or({
            if self.config.disabled {
                theme.colors.text_disabled
            } else {
                theme.colors.text_primary
            }
        });

        ResolvedInputStyle {
            surface,
            placeholder_color,
            affix_color,
            focus_outline: StyleProps::new()
                .border_color(theme.colors.primary_outline)
                .border_width(2.0)
                .border_radius(surface.border.radius.unwrap_or(0.0) + 2.0),
            focus_underline: StyleProps::new()
                .background(theme.colors.primary)
                .border_radius(0.0),
            cursor_style: StyleProps::new().background(text_color),
            clear_button_style: StyleProps::new()
                .background(theme.colors.text_quaternary)
                .border_radius(8.0),
            clear_icon_style: StyleProps::new()
                .size(10.0, 10.0)
                .color(theme.colors.bg_container),
            count_style: StyleProps::new()
                .color(theme.colors.text_tertiary)
                .font_size(font_size * 0.85),
        }
    }

    fn render_surface(
        &self,
        ctx: &mut UIRenderContext,
        width: f32,
        height: f32,
        style: StyleProps,
    ) {
        if self.config.variant == InputVariant::Underlined {
            let border_width = style.border.width.unwrap_or(1.0);
            let underline = StyleProps::new()
                .size(width, border_width)
                .background(style.border.color.unwrap_or([0.0, 0.0, 0.0, 0.0]));
            let mut surface = StyledSurface::from_rect(Rect::new(
                0.0,
                height - border_width,
                width,
                border_width,
            ))
            .style(underline);
            Component::render(&mut surface, ctx);
        } else {
            let mut surface =
                StyledSurface::from_rect(Rect::new(0.0, 0.0, width, height)).style(style);
            Component::render(&mut surface, ctx);
        }
    }

    fn render_focus(
        &self,
        ctx: &mut UIRenderContext,
        width: f32,
        height: f32,
        style: &ResolvedInputStyle,
    ) {
        if !self.focused || self.config.disabled || self.config.variant == InputVariant::Borderless
        {
            return;
        }

        if self.config.variant == InputVariant::Underlined {
            let mut focus = StyledSurface::from_rect(Rect::new(0.0, height - 2.0, width, 2.0))
                .style(style.focus_underline.size(width, 2.0));
            Component::render(&mut focus, ctx);
        } else {
            let focus_offset = 2.0;
            let mut focus = StyledSurface::from_rect(Rect::new(
                -focus_offset,
                -focus_offset,
                width + focus_offset * 2.0,
                height + focus_offset * 2.0,
            ))
            .style(
                style
                    .focus_outline
                    .size(width + focus_offset * 2.0, height + focus_offset * 2.0),
            );
            Component::render(&mut focus, ctx);
        }
    }
}

mod affixes;
mod content;
mod geometry;
mod text_body;

#[cfg(test)]
#[path = "rendering/clip_tests.rs"]
mod clip_tests;
