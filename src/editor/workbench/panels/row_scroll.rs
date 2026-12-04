//! 固定行高面板共用视口：溢出时持续显示滚动条，正文不占用滑块槽。
use crate::core::{Rect, UIRenderContext};
use crate::layout::scrollbar::VerticalScrollMetrics;

use super::{draw_panel_block, editor_colors};

#[derive(Clone, Copy)]
pub(in crate::editor::workbench) struct RowViewport {
    pub bounds: Rect,
    pub row_height: f32,
}

impl RowViewport {
    pub fn capacity(self) -> usize {
        (self.bounds.height / self.row_height).floor().max(0.0) as usize
    }

    pub fn max_rows(self, total: usize) -> usize {
        total.saturating_sub(self.capacity())
    }

    pub fn scrollbar(self, total: usize, from_bottom: usize) -> Option<VerticalScrollMetrics> {
        if self.capacity() == 0 {
            return None;
        }
        let max_rows = self.max_rows(total);
        let track = Rect::new(
            self.bounds.right() - 8.0,
            self.bounds.y,
            8.0,
            self.bounds.height,
        );
        // 尾部不足一行的空白仍属于视口；滑块端点与实际可见行端点一致。
        VerticalScrollMetrics::new(
            track,
            track.height + max_rows as f32 * self.row_height,
            max_rows.saturating_sub(from_bottom) as f32 * self.row_height,
        )
    }

    pub fn text_bounds(self, total: usize) -> Rect {
        Rect::new(
            self.bounds.x,
            self.bounds.y,
            (self.bounds.width - if self.max_rows(total) > 0 { 12.0 } else { 0.0 }).max(0.0),
            self.bounds.height,
        )
    }

    pub fn paint(self, ctx: &mut UIRenderContext, total: usize, from_bottom: usize) {
        if let Some(metrics) = self.scrollbar(total, from_bottom) {
            let colors = editor_colors(&ctx.theme);
            draw_panel_block(ctx, metrics.track, 4.0, colors.muted_surface);
            draw_panel_block(ctx, metrics.thumb, 4.0, colors.border);
        }
    }
}
