//! 可复用只读文档选择：只保存显示文本UTF-8边界，剪贴板和捕获由调用方负责。
use super::model::{MarkdownLayout, MarkdownRun};
use crate::core::{Point, Rect};
use std::ops::Range;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MarkdownSelection {
    pub anchor: usize,
    pub cursor: usize,
}
impl MarkdownSelection {
    pub fn range(self) -> Range<usize> {
        self.anchor.min(self.cursor)..self.anchor.max(self.cursor)
    }
    pub fn is_empty(self) -> bool {
        self.anchor == self.cursor
    }
}
impl MarkdownLayout {
    fn visit_selection(&self, mut visit: impl FnMut(&MarkdownRun, usize, &str)) {
        let mut offset = 0;
        let mut previous: Option<&MarkdownRun> = None;
        for run in self
            .chunks
            .iter()
            .flat_map(|chunk| &chunk.runs)
            .filter(|run| !run.carets.is_empty())
        {
            let prefix = if let Some(previous) = previous {
                if run.block_start {
                    "\n\n"
                } else if std::sync::Arc::ptr_eq(&previous.text, &run.text) {
                    previous
                        .text
                        .get(previous.range.end..run.range.start)
                        .filter(|gap| gap.contains('\n'))
                        .unwrap_or("")
                } else {
                    ""
                }
            } else {
                ""
            };
            visit(run, offset, prefix);
            offset += prefix.len() + run.range.len();
            previous = Some(run);
        }
    }
    /// 指针在同一逻辑坐标系中命中真实字体簇；拖到空白区取最近可读边界。
    pub fn selection_offset(&self, point: Point, origin: Point) -> Option<usize> {
        let point = Point::new(point.x - origin.x, point.y - origin.y);
        let mut best: Option<(f32, usize)> = None;
        self.visit_selection(|run, offset, prefix| {
            let distance_y =
                (run.bounds.y - point.y).max(0.0) + (point.y - run.bounds.bottom()).max(0.0);
            for &(byte, advance) in &run.carets {
                let distance = distance_y * 10_000.0 + (point.x - run.bounds.x - advance).abs();
                if best.is_none_or(|(old, _)| distance < old) {
                    best = Some((distance, offset + prefix.len() + byte));
                }
            }
        });
        best.map(|(_, offset)| offset)
    }
    /// 复制显示内容，保留逻辑段落/代码换行，软换行不进入剪贴板。
    pub fn selected_text(&self, selection: MarkdownSelection) -> String {
        let selected = selection.range();
        let mut result = String::new();
        self.visit_selection(|run, offset, prefix| {
            for (text, begin) in [
                (prefix, offset),
                (&run.text[run.range.clone()], offset + prefix.len()),
            ] {
                let start = selected.start.saturating_sub(begin).min(text.len());
                let end = selected.end.saturating_sub(begin).min(text.len());
                if start < end
                    && let Some(text) = text.get(start..end)
                {
                    result.push_str(text);
                }
            }
        });
        result
    }
    pub(super) fn selection_rects(&self, selection: MarkdownSelection) -> Vec<Rect> {
        let selected = selection.range();
        let mut rects = Vec::new();
        self.visit_selection(|run, offset, prefix| {
            let offset = offset + prefix.len();
            let start = selected.start.saturating_sub(offset).min(run.range.len());
            let end = selected.end.saturating_sub(offset).min(run.range.len());
            if start >= end {
                return;
            }
            let x = |byte| {
                run.carets
                    .iter()
                    .rev()
                    .find(|(offset, _)| *offset <= byte)
                    .map_or(0.0, |(_, x)| *x)
            };
            let left = x(start);
            rects.push(Rect::new(
                run.bounds.x + left,
                run.bounds.y,
                (x(end) - left).max(0.0),
                run.bounds.height,
            ));
        });
        rects
    }
}

#[cfg(test)]
#[path = "selection_tests.rs"]
mod tests;
