//! 补全滚动条的绘制、翻页和拖动共用唯一几何，未另存内容偏移。
use super::*;
use crate::editor::workbench::state::ai::AiComposerViewState;
use crate::layout::scrollbar::VerticalScrollMetrics;
pub(super) const ROW: f32 = 44.0;
pub(super) const HEADER: f32 = 28.0;
pub(super) fn scrollbar(view: &AiComposerViewState) -> Option<VerticalScrollMetrics> {
    let popup = view.popup;
    VerticalScrollMetrics::new(
        Rect::new(
            popup.right() - 7.0,
            popup.y + HEADER,
            6.0,
            popup.height - HEADER,
        ),
        view.candidates.len() as f32 * ROW,
        view.scroll_row as f32 * ROW,
    )
}
