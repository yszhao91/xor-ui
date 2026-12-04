//! Tree 的行滚动端点与共用滑块，宿主可保存唯一行位置。
use super::*;
use crate::core::{EventCtx, UiEvent};
use crate::data_display::collection_scroll::{CollectionScrollbar, CollectionViewport};
use crate::layout::scrollbar::VerticalScrollMetrics;
impl Tree {
    pub(super) fn full_row_capacity(&self) -> usize {
        (self.size.1 / self.config.row_height.max(1.0))
            .floor()
            .max(1.0) as usize
    }
    pub(super) fn scroll_content_height(&self) -> f32 {
        self.size.1
            + self
                .visible_row_count()
                .saturating_sub(self.full_row_capacity()) as f32
                * self.config.row_height.max(1.0)
    }
    pub(super) fn scrollbar_metrics(&self) -> Option<VerticalScrollMetrics> {
        CollectionScrollbar::metrics(
            Rect::new(0.0, 0.0, self.size.0, self.size.1),
            self.scroll_content_height(),
            self.effective_scroll_row() as f32 * self.config.row_height.max(1.0),
        )
    }
    pub(super) fn content_width(&self) -> f32 {
        (self.size.0
            - if self.scrollbar_metrics().is_some() {
                12.0
            } else {
                0.0
            })
        .max(0.0)
    }
    /// 当前夹取后的顶部行，供临时视图宿主持久化。
    pub fn current_scroll_row(&self) -> usize {
        self.effective_scroll_row()
    }
    /// 滚动槽的世界位置与组件呈现一致，避免宿主重复推导行数比例。
    pub(crate) fn scrollbar_world_metrics(&self) -> Option<VerticalScrollMetrics> {
        self.scrollbar_metrics().map(|m| VerticalScrollMetrics {
            track: self.transform.local_rect_to_world(m.track),
            thumb: self.transform.local_rect_to_world(m.thumb),
            max_offset: m.max_offset,
        })
    }
    pub(super) fn scroll_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> bool {
        let mut offset = self.effective_scroll_row() as f32 * self.config.row_height.max(1.0);
        let handled = self.scrollbar.handle(
            &self.transform,
            CollectionViewport {
                bounds: Rect::new(0.0, 0.0, self.size.0, self.size.1),
                content_height: self.scroll_content_height(),
                wheel_step: self.config.row_height.max(1.0),
            },
            &mut offset,
            ctx,
            event,
        );
        let current = self.effective_scroll_row();
        self.scroll_row = (offset / self.config.row_height.max(1.0)).round() as usize;
        if handled
            && self.scroll_row == current
            && let UiEvent::Wheel(w) = event
        {
            self.scroll_row = if w.delta_y < 0.0 {
                current.saturating_add(1).min(
                    self.visible_row_count()
                        .saturating_sub(self.full_row_capacity()),
                )
            } else {
                current.saturating_sub(1)
            };
        }
        handled
    }
}
