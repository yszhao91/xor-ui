//! 目录图标网格：仅绘制可见条目，绘制、预览需求和命中共用几何。
use super::*;
use crate::editor::workbench::{
    panels::drawing::{draw_label, draw_panel_block},
    state::EditorWorkbenchState,
};
pub(super) const STEP: f32 = 112.0;
pub(in crate::editor::workbench) fn columns(rect: Rect) -> usize {
    ((rect.width / 100.0).floor() as usize).max(1)
}
pub(in crate::editor::workbench) fn tiles(
    rect: Rect,
    browser: &ProjectBrowserState,
) -> Vec<(EditorProjectEntry, Rect)> {
    let Some(page) = browser.pages.get(&browser.current) else {
        return Vec::new();
    };
    let columns = columns(rect);
    let rows = ((rect.height / STEP).floor() as usize).max(1);
    let max_scroll = page.entries.len().div_ceil(columns).saturating_sub(rows);
    let first = browser.grid_row.min(max_scroll) * columns;
    let width = rect.width / columns as f32;
    page.entries
        .iter()
        .skip(first)
        .take(rows * columns)
        .enumerate()
        .map(|(i, e)| {
            (
                e.clone(),
                Rect::new(
                    rect.x + (i % columns) as f32 * width,
                    rect.y + (i / columns) as f32 * STEP,
                    (width - 6.0).max(0.0),
                    STEP - 6.0,
                ),
            )
        })
        .collect()
}
pub(in crate::editor::workbench) fn asset_for_path<'a>(
    state: &'a EditorWorkbenchState,
    path: &str,
) -> Option<&'a EditorAsset> {
    let absolute = format!(
        "{}/{}",
        state.asset_root_path.trim_end_matches(['/', '\\']),
        path
    )
    .replace('\\', "/");
    state
        .asset_source_index
        .get(&absolute)
        .and_then(|i| state.assets.get(*i))
}
pub(in crate::editor::workbench) fn render(
    ctx: &mut UIRenderContext,
    rect: Rect,
    state: &mut EditorWorkbenchState,
) {
    let colors = theme::editor_colors(&ctx.theme);
    for (entry, tile) in tiles(rect, &state.project_browser) {
        let selected = state.project_browser.selected.as_deref() == Some(&entry.path);
        if let Some(asset) = asset_for_path(state, &entry.path).filter(|a| a.thumbnail.is_some()) {
            let mut view = crate::AssetItemView::new(asset.clone().into_ui_item())
                .compact(false)
                .show_metadata(false)
                .selected(selected)
                .size(tile.width, tile.height)
                .position(tile.x, tile.y);
            view = view.hovered(state.project_browser.hovered.as_deref() == Some(&entry.path));
            view.update_transform(&Transform2D::identity());
            view.render(ctx);
        } else {
            if selected {
                draw_panel_block(ctx, tile, 0.0, colors.active_surface);
            } else if state.project_browser.hovered.as_deref() == Some(&entry.path) {
                draw_panel_block(ctx, tile, 0.0, colors.hover_surface);
            }
            ctx.draw_icon_key(
                &crate::file_icon_key(
                    &entry.name,
                    entry.directory,
                    false,
                    ctx.theme.colors.text_primary[0] < 0.5,
                ),
                crate::Point::new(tile.x + (tile.width - 32.0) / 2.0, tile.y + 16.0),
                32.0,
                colors.text,
            );
            let name: String = entry
                .name
                .chars()
                .take((tile.width / 7.0).max(1.0) as usize)
                .collect();
            draw_label(ctx, &name, tile.x + 4.0, tile.y + 76.0, 12.0, colors.text);
        }
    }
    if state
        .project_browser
        .pages
        .get(&state.project_browser.current)
        .is_some_and(|p| p.entries.is_empty())
    {
        draw_label(
            ctx,
            "空目录",
            rect.x + 8.0,
            rect.y + 24.0,
            12.0,
            colors.subtle_text,
        );
    }
}
