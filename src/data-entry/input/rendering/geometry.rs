//! 候选窗在事件当次重算，不能使用前一帧尚未包含本次拼音的光标矩形。
use super::*;

impl Input {
    fn single_line_cursor_with(&self, mut measure: impl FnMut(&str, f32) -> f32) -> Rect {
        let width = self
            .config
            .style
            .and_then(|s| s.width)
            .unwrap_or(self.size.0);
        let height = self.get_actual_height();
        let font = self
            .resolved_style(width, height)
            .surface
            .text
            .font_size
            .unwrap_or_else(|| self.config.size.get_input_font_size());
        let viewport = self.text_viewport_with(width, height, font, |s| measure(s, font));
        let advance = self.caret_advance_with(|s| measure(s, font));
        let scroll = if self.focused {
            (advance - (viewport.width - 1.0).max(0.0)).max(0.0)
        } else {
            0.0
        };
        let caret_height = (font + 6.0).min((height - 4.0).max(1.0));
        let (x, y) = self
            .transform
            .local_to_world(viewport.x - scroll + advance, (height - caret_height) * 0.5);
        Rect::new(x, y, 1.0, caret_height)
    }
    pub(in crate::data_entry::input) fn prepare_single_line_cursor(&mut self) {
        if let Ok(fonts) = crate::core::font::FontSystem::shared() {
            self.cursor_world_rect =
                self.single_line_cursor_with(|s, size| fonts.shape_text(s, size).width);
        }
    }
    /// 返回与正文滚动及组合光标一致的世界逻辑像素矩形，供IME定位。
    pub fn get_cursor_rect(&self, ctx: &UIRenderContext) -> Rect {
        if self.config.input_type == InputType::Textarea {
            self.cursor_world_rect
        } else {
            self.single_line_cursor_with(|s, size| ctx.measure_text(s, size))
        }
    }
}
