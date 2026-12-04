//! 原 Input 的真正多行布局、绘制与交互；文本仍归原 text_graphemes。
use super::*;
#[path = "textarea/interaction.rs"]
mod interaction;
#[path = "textarea/layout.rs"]
mod layout;
#[path = "textarea/rendering.rs"]
mod rendering;
#[cfg(test)]
#[path = "textarea/tests.rs"]
mod tests;
#[derive(Debug, Clone, Default)]
pub(super) struct TextAreaLine {
    pub start: usize,
    pub end: usize,
    pub offsets: Vec<f32>,
}
#[derive(Debug, Clone, Default)]
pub(super) struct TextAreaState {
    pub lines: Vec<TextAreaLine>,
    pub viewport: Rect,
    pub font_size: f32,
    pub line_height: f32,
    pub scroll_y: f32,
    pub max_offset: f32,
    pub preferred_x: Option<f32>,
    pub drag: Option<(f32, f32)>,
    pub reveal_cursor: bool,
    pub dirty: bool,
}
impl TextAreaState {
    pub fn invalidate(&mut self) {
        self.dirty = true;
        self.reveal_cursor = true;
    }
    pub fn line_at_cursor(&self, cursor: usize) -> usize {
        self.lines
            .iter()
            .rposition(|line| line.start <= cursor)
            .unwrap_or(0)
    }
    pub fn caret_local(&self, cursor: usize) -> Rect {
        let index = self.line_at_cursor(cursor);
        let x = self.lines.get(index).map_or(0.0, |line| {
            line.offsets
                .get(cursor.saturating_sub(line.start))
                .copied()
                .unwrap_or_else(|| line.offsets.last().copied().unwrap_or(0.0))
        });
        Rect::new(
            self.viewport.x + x,
            self.viewport.y + index as f32 * self.line_height - self.scroll_y,
            1.0,
            self.line_height,
        )
    }
    pub fn hit_local(&self, x: f32, y: f32) -> usize {
        let row = ((y - self.viewport.y + self.scroll_y) / self.line_height.max(1.0))
            .floor()
            .max(0.0) as usize;
        let Some(line) = self.lines.get(row.min(self.lines.len().saturating_sub(1))) else {
            return 0;
        };
        let target = (x - self.viewport.x).max(0.0);
        let index = line
            .offsets
            .windows(2)
            .position(|pair| target < (pair[0] + pair[1]) * 0.5)
            .unwrap_or(line.end - line.start);
        line.start + index
    }
}
