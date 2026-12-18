//! 项目资源面板。
mod empty_actions;
mod presentation;
pub(in crate::editor::workbench) use empty_actions::buttons as project_empty_buttons;

use xor_ui::core::component::Component;
use xor_ui::core::transform::Transform2D;
use xor_ui::core::{Rect, UIRenderContext, current_theme};
use xor_ui::data_display::CheckableTag;
use xor_ui::general::AssetItemView;
use xor_ui::{Input, InputVariant, StyleProps};

use super::super::EditorAsset;
use super::super::layout;
use super::super::model::AssetFilter;
use super::super::state::EditorWorkbenchState;
use super::{draw_label, draw_panel_block, editor_chip, editor_colors};

#[cfg(test)]
pub(in crate::editor::workbench) fn selected_asset(
    state: &EditorWorkbenchState,
) -> Option<EditorAsset> {
    state
        .assets
        .iter()
        .find(|asset| state.selected_asset_id.as_deref() == Some(asset.id.as_str()))
        .cloned()
}

pub(in crate::editor::workbench) fn project_filter_rects(rect: Rect) -> Vec<(AssetFilter, Rect)> {
    layout::project_filter_rects(rect)
}

pub(in crate::editor::workbench) fn project_filter_tag_for_chip(
    filter: AssetFilter,
    chip: Rect,
    active: bool,
) -> CheckableTag {
    editor_chip(filter.display_label(), chip, active)
}

pub(in crate::editor::workbench) fn project_asset_tiles(
    rect: Rect,
    state: &EditorWorkbenchState,
) -> Vec<(EditorAsset, Rect)> {
    let skip = effective_scroll_row(rect, state) * layout::project_tile_columns(rect);
    state
        .visible_asset_indices
        .iter()
        .skip(skip)
        .filter_map(|index| state.assets.get(*index))
        .zip(layout::project_asset_tile_rects(rect))
        .map(|(asset, tile)| (asset.clone(), tile))
        .collect()
}

pub(in crate::editor::workbench) fn configure_project_search(input: &mut Input, rect: Rect) {
    let colors = editor_colors(&current_theme());
    let bounds = layout::project_search_rect(rect);
    input.size = (bounds.width, bounds.height);
    input.transform_mut().set_position(bounds.x, bounds.y);
    input.config.placeholder = xor_ui::t("editor.search_assets");
    input.config.prefix = None;
    input.config.prefix_icon = Some(xor_ui::SemanticIcon::Search);
    input.config.variant = InputVariant::Outlined;
    input.config.style = Some(
        StyleProps::new()
            .size(bounds.width, bounds.height)
            .border_radius(6.0)
            .font_size(12.0)
            .background(colors.muted_surface)
            .border_color(colors.border)
            .border_width(1.0)
            .placeholder_color(colors.subtle_text)
            .affix_color(colors.accent),
    );
    input.update_transform(&Transform2D::identity());
}

pub(in crate::editor::workbench) fn configure_project_directory(
    select: &mut xor_ui::Select,
    rect: Rect,
) {
    let r = layout::project_directory_rect(rect);
    select.transform.set_position(r.x, r.y);
    select.size = (r.width, r.height);
    select.update_transform(&Transform2D::identity());
}

pub(in crate::editor::workbench) fn asset_item_view_for_tile(
    asset: EditorAsset,
    tile: Rect,
    selected: bool,
) -> AssetItemView {
    let mut view = AssetItemView::new(asset.into_ui_item())
        .compact(tile.height < layout::PROJECT_PREVIEW_HEIGHT)
        .selected(selected)
        .size(tile.width, tile.height)
        .position(tile.x, tile.y);
    view.update_transform(&Transform2D::identity());
    view
}

pub(super) fn render(ctx: &mut UIRenderContext, rect: Rect, state: &mut EditorWorkbenchState) {
    let colors = editor_colors(&ctx.theme);
    configure_project_search(&mut state.project_search, rect);
    Component::render(&mut state.project_search, ctx);
    configure_project_directory(&mut state.project_directory, rect);
    Component::render(&mut state.project_directory, ctx);

    for (filter, chip) in project_filter_rects(rect) {
        let mut filter_tag =
            project_filter_tag_for_chip(filter, chip, state.asset_filter == filter);
        filter_tag.tag.hovered = state
            .hovered_asset_filter
            .as_ref()
            .and_then(|hover| hover.for_panel("project"))
            .copied()
            == Some(filter);
        Component::render(&mut filter_tag, ctx);
    }

    state.asset_scroll_row = effective_scroll_row(rect, state);
    let tiles = project_asset_tiles(rect, state);
    for (asset, tile) in &tiles {
        let selected = state.selected_asset_id.as_deref() == Some(asset.id.as_str());
        let hovered = state
            .hovered_asset_id
            .as_ref()
            .and_then(|hover| hover.for_panel("project"))
            .map(String::as_str)
            == Some(asset.id.as_str());
        // 同屏同名资源显示最短可区分路径。仅修改绘制副本，拖放与打开仍使用原稳定身份。
        let mut display = asset.clone();
        if state.project_browser.catalog {
            display.name = presentation::distinct_name(asset, &tiles);
        }
        let mut asset_view = asset_item_view_for_tile(display, *tile, selected).hovered(hovered);
        asset_view.render(ctx);
    }

    if state.visible_asset_indices.is_empty() {
        let (title, hint) = if state.assets.is_empty() {
            ("workbench.assets.empty", "workbench.assets.empty_hint")
        } else {
            (
                "workbench.assets.no_matches",
                "workbench.assets.search_hint",
            )
        };
        empty_actions::render(
            ctx,
            layout::project_assets_rect(rect),
            &xor_ui::t(title),
            &xor_ui::t(hint),
            state.assets.is_empty(),
        );
    }

    if let Some(drag) = state.asset_drag.as_ref().filter(|drag| drag.active) {
        let badge = Rect::new(drag.current.x + 12.0, drag.current.y + 12.0, 132.0, 26.0);
        draw_panel_block(ctx, badge, 6.0, colors.active_surface);
        draw_label(
            ctx,
            &xor_ui::t("workbench.assets.drag_hint"),
            badge.x + 8.0,
            badge.y + 13.0,
            10.0,
            colors.text,
        );
    }
    if let Some(metrics) = scrollbar_metrics(rect, state) {
        crate::data_display::collection_scroll::CollectionScrollbar::paint(ctx, Some(metrics));
    }
    presentation::render_footer(ctx, layout::project_footer_rect(rect), state);
}

/// 卡片窗口与显示复用容量，末端仍显示完整卡片而不截断。
pub(in crate::editor::workbench) fn scroll_geometry(
    rect: Rect,
    state: &EditorWorkbenchState,
) -> (usize, f32) {
    let columns = layout::project_tile_columns(rect);
    let tiles = layout::project_asset_tile_rects(rect);
    let capacity = tiles.len().div_ceil(columns).max(1);
    let step = tiles.first().map_or(1.0, |r| r.height + 12.0);
    (
        state
            .visible_asset_indices
            .len()
            .div_ceil(columns)
            .saturating_sub(capacity),
        step,
    )
}
pub(in crate::editor::workbench) fn effective_scroll_row(
    rect: Rect,
    state: &EditorWorkbenchState,
) -> usize {
    state.asset_scroll_row.min(scroll_geometry(rect, state).0)
}
pub(in crate::editor::workbench) fn scrollbar_metrics(
    rect: Rect,
    state: &EditorWorkbenchState,
) -> Option<crate::layout::scrollbar::VerticalScrollMetrics> {
    let bounds = layout::project_assets_rect(rect);
    let (max, step) = scroll_geometry(rect, state);
    crate::data_display::collection_scroll::CollectionScrollbar::metrics(
        bounds,
        bounds.height + max as f32 * step,
        effective_scroll_row(rect, state) as f32 * step,
    )
}
