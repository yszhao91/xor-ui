//! 外部行内控件复用实际虚拟行与文本几何，不另维护一套行号。
use super::*;
impl Tree {
    /// 将已存在的可见键滚入视口；不展开未知结构。
    pub fn reveal_key(&mut self, key: &str) {
        let Some(row) = self.view.row_index(key) else {
            return;
        };
        let first = self.effective_scroll_row();
        let capacity = (self.size.1 / self.config.row_height.max(1.0))
            .floor()
            .max(1.0) as usize;
        if row < first {
            self.scroll_row = row;
        } else if row >= first + capacity {
            self.scroll_row = row + 1 - capacity;
        }
    }
    /// 返回文字起点至行尾的局部矩形，供命名Input使用。
    pub fn row_content_rect(&self, key: &str) -> Option<Rect> {
        let row = self.view.row_index(key)?;
        let (_, node) = self.model.row_by_key(key)?;
        let x = 26.0
            + node.depth as f32 * self.config.indent
            + if node.icon.is_some() || node.named_icon.is_some() {
                22.0
            } else {
                0.0
            };
        let y = (row as f32 - self.effective_scroll_row() as f32) * self.config.row_height;
        if y < 0.0 || y + self.config.row_height > self.size.1 {
            return None;
        }
        Some(Rect::new(
            x,
            y,
            (self.content_width() - x - 4.0).max(0.0),
            self.config.row_height,
        ))
    }
}
