//! 选中上下文来自原工作台事实；仅呈现，不在AI面板私自修改场景选择。
use super::*;
use crate::editor::workbench::state::ai::AiContextSource;
mod facts;
/// 原事实投影同时服务绘制与命中，不保存附件/标签模型。
pub(in crate::editor::workbench) struct ContextChip {
    pub key: &'static str,
    pub label: String,
    pub bounds: Rect,
    pub source: Option<AiContextSource>,
}

impl ContextChip {
    /// 原reconcile与Tooltip共用同一事实/几何核验；不借旧hover替新源签名。
    pub(in crate::editor::workbench) fn matches(
        &self,
        key: &str,
        bounds: Rect,
        source: &AiContextSource,
    ) -> bool {
        self.key == key && self.bounds == bounds && self.source.as_ref() == Some(source)
    }
}

pub(in crate::editor::workbench) fn chips(
    panel: Rect,
    state: &EditorWorkbenchState,
) -> Vec<ContextChip> {
    if geometry::compact(panel) {
        return Vec::new();
    }
    let input = geometry::composer_rect(panel);
    let width = ((input.width - 8.0) / 2.0).max(0.0);
    facts::entries(state)
        .into_iter()
        .enumerate()
        .map(|(index, fact)| ContextChip {
            key: fact.key,
            label: fact.label,
            source: fact.source,
            bounds: Rect::new(
                input.x + index as f32 * (width + 8.0),
                input.y + 7.0,
                width,
                geometry::context_height(panel) - 4.0,
            ),
        })
        .collect()
}

/// 先用同一原context行拒绝无关指针，不在其它面板Move时反复遍历事实目录。
pub(in crate::editor::workbench) fn hit(
    panel: Rect,
    state: &EditorWorkbenchState,
    point: crate::Point,
) -> Option<ContextChip> {
    if geometry::compact(panel) {
        return None;
    }
    let input = geometry::composer_rect(panel);
    let row = Rect::new(
        input.x,
        input.y + 7.0,
        input.width,
        geometry::context_height(panel) - 4.0,
    );
    if !row.contains(point) {
        return None;
    }
    chips(panel, state)
        .into_iter()
        .find(|chip| chip.bounds.contains(point))
}

pub(super) fn render(ctx: &mut UIRenderContext, panel: Rect, state: &EditorWorkbenchState) {
    let colors = editor_colors(&ctx.theme);
    for chip in chips(panel, state) {
        let bounds = chip.bounds;
        let label =
            crate::core::text_fit::fit_text(ctx, &chip.label, (bounds.width - 8.0).max(0.0), 11.5);
        draw_panel_block(ctx, bounds, 4.0, colors.muted_surface);
        ctx.push_clip(bounds);
        draw_label(
            ctx,
            &label,
            bounds.x + 4.0,
            bounds.y + 7.0,
            11.5,
            colors.muted_text,
        );
        ctx.pop_clip();
    }
}
