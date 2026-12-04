//! 输入框前后缀绘制及共享清除按钮命中几何。

use super::*;

impl Input {
    pub(in crate::data_entry::input) fn render_text(
        ctx: &mut UIRenderContext,
        text: impl Into<String>,
        x: f32,
        y: f32,
        align: TextAlign,
        baseline: TextBaseline,
        style: StyleProps,
    ) {
        let mut text = StyledText::new(text)
            .position(x, y)
            .align(align)
            .baseline(baseline)
            .style(style);
        Component::render(&mut text, ctx);
    }

    pub(super) fn render_icon(
        ctx: &mut UIRenderContext,
        icon: SemanticIcon,
        x: f32,
        y: f32,
        size: f32,
        style: StyleProps,
    ) {
        let mut icon = StyledIcon::new(icon, size)
            .position(x, y)
            .style(style.size(size, size));
        Component::render(&mut icon, ctx);
    }

    /// 返回清除按钮的本地命中区域，确保绘制与事件使用同一套几何计算。
    pub(in crate::data_entry::input) fn clear_button_rect(&self) -> Option<Rect> {
        if !self.config.allow_clear
            || self.config.value.is_empty()
            || self.config.disabled
            || self.config.read_only
        {
            return None;
        }
        let width = self
            .config
            .style
            .and_then(|style| style.width)
            .unwrap_or(self.size.0);
        let height = self
            .config
            .style
            .and_then(|style| style.height)
            .unwrap_or_else(|| self.get_actual_height());
        let resolved = self.resolved_style(width, height);
        let font_size = resolved
            .surface
            .text
            .font_size
            .unwrap_or_else(|| self.config.size.get_input_font_size());
        let mut right_x = width - self.text_padding_x().1;
        if self.config.show_count {
            let count_text = if let Some(max) = self.config.max_length {
                format!("{}/{}", self.text_graphemes.len(), max)
            } else {
                self.text_graphemes.len().to_string()
            };
            right_x -= font_size * count_text.len() as f32 * 0.6 + 8.0;
        }
        Some(Rect::new(right_x - 16.0, height / 2.0 - 8.0, 16.0, 16.0))
    }
}
