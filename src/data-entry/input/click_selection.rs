//! 文本连续点按与整词/逻辑行拖选；沿用 Input 字素索引，不复制正文或文档历史。
//! 对照 egui 0.36.2 TextCursorState，原生 Down→Click 与显式 DoubleClick 共用选区规则。
use super::*;
use crate::core::Point;
use web_time::{Duration, Instant};

mod ranges;
#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Default)]
pub(super) struct ClickSelection {
    last: Option<(Point, Instant)>,
    count: u8,
    // 原始整词/整行范围只作为本次拖拽锚点；最终选区仍归 Input.selection_range。
    unit: Option<(u8, usize, usize)>,
    suppress_release_click: bool,
}

impl ClickSelection {
    fn begin(&mut self, point: Point, now: Instant, double: bool) -> u8 {
        let nearby = self.last.is_some_and(|(previous, time)| {
            now.saturating_duration_since(time) <= Duration::from_millis(500)
                && (point.x - previous.x).hypot(point.y - previous.y) <= 6.0
        });
        self.count = if double {
            2
        } else if nearby {
            self.count % 3 + 1
        } else {
            1
        };
        self.last = Some((point, now));
        self.unit = None;
        self.suppress_release_click = false;
        self.count
    }

    pub(super) fn break_series(&mut self) {
        self.last = None;
        self.count = 0;
    }

    pub(super) fn finish(&mut self, released_as_click: bool) {
        self.unit = None;
        // 某些宿主在 Up 后再派发 Click，不能把刚完成的拖选/整词选区收拢。
        self.suppress_release_click = !released_as_click;
    }

    pub(super) fn consume_release_click(&mut self) -> bool {
        std::mem::take(&mut self.suppress_release_click)
    }
}

impl Input {
    pub(super) fn begin_pointer_selection(&mut self, point: Point, double: bool) {
        let count = self.click_selection.begin(point, Instant::now(), double);
        if count == 1 {
            return;
        }
        let (start, end) = self.click_selection_range(self.cursor_position, count);
        self.selection_range = (start < end).then_some((start, end));
        self.selection_anchor = Some(start);
        self.cursor_position = end;
        self.pointer_selection_anchor = Some(start);
        self.click_selection.unit = Some((count, start, end));
    }

    pub(super) fn extend_pointer_selection(&mut self, point: Point) {
        self.set_cursor_from_point(point.x, point.y, true);
        let Some((count, start, end)) = self.click_selection.unit else {
            return;
        };
        let (next_start, next_end) = self.click_selection_range(self.cursor_position, count);
        let (low, high, backwards) = if next_start < start {
            (next_start, end, true)
        } else {
            (start, next_end.max(end), false)
        };
        let len = self.text_graphemes.len();
        let (low, high) = (low.min(len), high.min(len));
        self.selection_range = (low < high).then_some((low, high));
        self.cursor_position = if backwards { low } else { high };
        self.selection_anchor = Some(if backwards { high } else { low });
    }

    fn click_selection_range(&self, cursor: usize, count: u8) -> (usize, usize) {
        if self.config.input_type == InputType::Password {
            // 遮盖字符不暴露密码分词边界，显隐开关不改变此规则。
            (0, self.text_graphemes.len())
        } else if count >= 3 {
            ranges::line(&self.text_graphemes, cursor)
        } else {
            ranges::word(&self.text_graphemes, cursor)
        }
    }
}
