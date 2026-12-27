//! Table 正文独立滚动，表头和分页固定；溢出默认显示可拖动滑块。
use super::*;
use crate::data_display::collection_scroll::{CollectionScrollbar, CollectionViewport};
impl Table {
    /// 约束表格高度，正文溢出自动滚动。
    pub fn height(mut self, height: f32) -> Self {
        self.viewport_height = Some(height.max(0.0));
        self
    }
    pub(super) fn viewport_height(&self) -> f32 {
        self.viewport_height
            .or(self.layout_props.max_height)
            .unwrap_or_else(|| self.natural_height())
    }
    pub(super) fn body_height(&self) -> f32 {
        (self.viewport_height() - self.header_height() - self.footer_height()).max(0.0)
    }
    pub(super) fn scroll_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> bool {
        let bounds = self.body_rect();
        let content = self.content_height();
        let step = self.row_height();
        self.scrollbar.handle(
            &self.transform,
            CollectionViewport {
                bounds,
                content_height: content,
                wheel_step: step,
            },
            &mut self.scroll_offset,
            ctx,
            event,
        )
    }
    pub(super) fn scrollbar_metrics(
        &self,
    ) -> Option<crate::layout::scrollbar::VerticalScrollMetrics> {
        CollectionScrollbar::metrics(self.body_rect(), self.content_height(), self.scroll_offset)
    }
    pub(super) fn body_width(&self) -> f32 {
        (self.width
            - if self.scrollbar_metrics().is_some() {
                12.0
            } else {
                0.0
            })
        .max(0.0)
    }
}
