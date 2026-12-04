//! painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl Tag {
    pub(super) fn render_local_content(&mut self, ctx: &mut UIRenderContext) {
        if !self.config.visible {
            return;
        }

        let theme = current_theme();
        let width = self.get_actual_width();
        let height = self.get_actual_height();
        self.size = (width, height);

        let style = self.resolved_style(&theme, width, height);
        let padding = Self::resolved_padding(style);
        let font_size = Self::resolved_font_size(style);
        let text_color = style
            .text
            .color
            .unwrap_or_else(|| self.config.color.get_text_color(&theme));

        let mut surface = StyledSurface::new(width, height).style(style);
        Component::render(&mut surface, ctx);

        let mut text = StyledText::new(self.config.text.as_str())
            .position(padding.left, height / 2.0)
            .align(TextAlign::Left)
            .baseline(TextBaseline::Middle)
            .style(StyleProps::new().color(text_color).font_size(font_size));
        Component::render(&mut text, ctx);

        if self.config.closable {
            let close_x = padding.left + self.text_width(font_size) + 4.0;
            let close_color = if self.hovered {
                text_color
            } else {
                theme.colors.text_tertiary
            };
            let icon_size = (font_size * 0.9).max(1.0);
            let mut close_icon = StyledIcon::new(SemanticIcon::Close, icon_size)
                .position(close_x - icon_size / 2.0, height / 2.0 - icon_size / 2.0)
                .style(
                    StyleProps::new()
                        .size(icon_size, icon_size)
                        .color(close_color),
                );
            Component::render(&mut close_icon, ctx);
        }
    }
}
