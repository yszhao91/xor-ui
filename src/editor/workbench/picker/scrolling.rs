//! 组件/对象选择器全部候选可达；搜索和键盘选择保持可见。
use super::*;
use crate::data_display::collection_scroll::{CollectionScrollbar, CollectionViewport};
impl WorkbenchPicker {
    pub(super) fn row_capacity(&self) -> usize {
        (self.list_rect().height / ROW_HEIGHT).floor().max(1.0) as usize
    }
    pub(super) fn clamp_scroll(&mut self) {
        self.scroll_row = self
            .scroll_row
            .min(self.visible.len().saturating_sub(self.row_capacity()));
    }
    pub(super) fn keep_selected_visible(&mut self) {
        let capacity = self.row_capacity();
        if self.selected < self.scroll_row {
            self.scroll_row = self.selected;
        } else if self.selected >= self.scroll_row + capacity {
            self.scroll_row = self.selected + 1 - capacity;
        }
        self.clamp_scroll();
    }
    fn scroll_content_height(&self) -> f32 {
        self.list_rect().height
            + self.visible.len().saturating_sub(self.row_capacity()) as f32 * ROW_HEIGHT
    }
    pub(super) fn scrollbar_metrics(
        &self,
    ) -> Option<crate::layout::scrollbar::VerticalScrollMetrics> {
        CollectionScrollbar::metrics(
            self.list_rect(),
            self.scroll_content_height(),
            self.scroll_row as f32 * ROW_HEIGHT,
        )
    }
    pub(super) fn scroll_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> bool {
        let bounds = self.list_rect();
        let content = self.scroll_content_height();
        let mut offset = self.scroll_row as f32 * ROW_HEIGHT;
        let handled = self.scrollbar.handle(
            &self.transform,
            CollectionViewport {
                bounds,
                content_height: content,
                wheel_step: ROW_HEIGHT,
            },
            &mut offset,
            ctx,
            event,
        );
        let current = self.scroll_row;
        self.scroll_row = (offset / ROW_HEIGHT).round() as usize;
        if handled
            && self.scroll_row == current
            && let UiEvent::Wheel(w) = event
        {
            self.scroll_row = if w.delta_y < 0.0 {
                current
                    .saturating_add(1)
                    .min(self.visible.len().saturating_sub(self.row_capacity()))
            } else {
                current.saturating_sub(1)
            };
        }
        handled
    }
}
