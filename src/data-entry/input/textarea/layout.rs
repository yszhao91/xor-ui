//! 硬换行与实际整形宽度共同决定行界；点击、光标和渲染共享同一份几何。
use super::*;
impl Input {
    pub(in crate::data_entry::input) fn layout_textarea(
        &mut self,
        viewport: Rect,
        font_size: f32,
        mut measure: impl FnMut(&str) -> f32,
    ) {
        let text_view = Rect::new(
            viewport.x,
            viewport.y,
            (viewport.width - 10.0).max(1.0),
            viewport.height,
        );
        if self.textarea.dirty
            || self.textarea.lines.is_empty()
            || self.textarea.viewport != text_view
            || self.textarea.font_size != font_size
        {
            let mut lines = Vec::new();
            let mut current = TextAreaLine {
                start: 0,
                end: 0,
                offsets: vec![0.0],
            };
            let mut prefix = String::new();
            let display = self.text_display();
            for index in 0..display.len() {
                let grapheme = display.grapheme(index);
                if grapheme == "\n" || grapheme == "\r\n" {
                    current.end = index;
                    lines.push(current);
                    current = TextAreaLine {
                        start: index + 1,
                        end: index + 1,
                        offsets: vec![0.0],
                    };
                    prefix.clear();
                    continue;
                }
                prefix.push_str(grapheme);
                let mut width = measure(&prefix);
                if width > text_view.width && index > current.start {
                    current.end = index;
                    lines.push(current);
                    current = TextAreaLine {
                        start: index,
                        end: index,
                        offsets: vec![0.0],
                    };
                    prefix.clear();
                    prefix.push_str(grapheme);
                    width = measure(&prefix);
                }
                current.end = index + 1;
                current.offsets.push(width);
            }
            lines.push(current);
            self.textarea.lines = lines;
            self.textarea.viewport = text_view;
            self.textarea.font_size = font_size;
            self.textarea.line_height = font_size + 6.0;
            self.textarea.dirty = false;
        }
        self.textarea.max_offset = (self.textarea.lines.len() as f32 * self.textarea.line_height
            - text_view.height)
            .max(0.0);
        let cursor = self.text_display().caret;
        if self.textarea.reveal_cursor {
            let row = self.textarea.line_at_cursor(cursor) as f32 * self.textarea.line_height;
            if row < self.textarea.scroll_y {
                self.textarea.scroll_y = row;
            }
            if row + self.textarea.line_height > self.textarea.scroll_y + text_view.height {
                self.textarea.scroll_y = row + self.textarea.line_height - text_view.height;
            }
            self.textarea.reveal_cursor = false;
        }
        self.textarea.scroll_y = self.textarea.scroll_y.clamp(0.0, self.textarea.max_offset);
        let local = self.textarea.caret_local(cursor);
        let (x, y) = self.transform.local_to_world(local.x, local.y);
        self.cursor_world_rect = Rect::new(x, y, local.width, local.height);
    }
    pub(in crate::data_entry::input) fn prepare_textarea_metrics(&mut self) {
        let Ok(fonts) = crate::core::font::FontSystem::shared() else {
            return;
        };
        let width = self
            .config
            .style
            .and_then(|s| s.width)
            .unwrap_or(self.size.0);
        let font = self
            .config
            .style
            .and_then(|s| s.text.font_size)
            .unwrap_or_else(|| self.config.size.get_input_font_size());
        let viewport = self.text_viewport_with(width, self.get_actual_height(), font, |text| {
            fonts.shape_text(text, font).width
        });
        self.layout_textarea(viewport, font, |text| fonts.shape_text(text, font).width);
    }
}
