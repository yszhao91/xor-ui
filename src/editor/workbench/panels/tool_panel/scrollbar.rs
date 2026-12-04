//! 所有宿主工具正文统一保留滑块槽，滚动几何复用布局组件。
use super::ToolPanelLayout;
use crate::core::{Rect, UIRenderContext};
use crate::layout::scrollbar::VerticalScrollMetrics;

pub(in crate::editor::workbench) fn metrics(
    layout: &ToolPanelLayout,
    offset: f32,
) -> Option<VerticalScrollMetrics> {
    let bounds = layout.content_clip;
    VerticalScrollMetrics::new(
        Rect::new(bounds.right() + 4.0, bounds.y, 8.0, bounds.height),
        bounds.height + layout.max_scroll,
        offset,
    )
}

pub(super) fn paint(ctx: &mut UIRenderContext, layout: &ToolPanelLayout, offset: f32) {
    if let Some(metrics) = metrics(layout, offset) {
        let colors = crate::editor::workbench::theme::editor_colors(&ctx.theme);
        crate::editor::workbench::panels::draw_panel_block(
            ctx,
            metrics.track,
            4.0,
            colors.muted_surface,
        );
        crate::editor::workbench::panels::draw_panel_block(ctx, metrics.thumb, 4.0, colors.border);
    }
}
