//! 编辑器工作台组件化呈现与面板适配。

use super::*;

#[cfg(test)]
#[path = "presentation/deferred_edit_tests.rs"]
mod deferred_edit_tests;
mod hierarchy;
#[path = "presentation/input.rs"]
mod input;
#[path = "presentation/menu.rs"]
mod menu;
mod project;
mod shell_visual;
mod status;
mod titlebar;
mod tool_groups;
mod tool_shelf;
mod toolbar;

pub(super) use menu::{MenuEditSource, MenuEditState};
pub(super) use status::{StatusModelKey, StatusStyleKey};
pub(super) use toolbar::model::ToolbarModelKey;

impl EditorWorkbench {
    #[cfg(test)]
    pub(super) fn selected_entity(state: &EditorWorkbenchState) -> EditorEntity {
        panels::selected_entity(state)
    }

    #[cfg(test)]
    pub(super) fn selected_asset(state: &EditorWorkbenchState) -> Option<EditorAsset> {
        panels::selected_asset(state)
    }

    #[cfg(test)]
    pub(super) fn hierarchy_entity_rows(
        rect: Rect,
        entities: &[EditorEntity],
    ) -> Vec<(EditorEntity, Rect)> {
        panels::hierarchy_entity_rows(rect, entities)
    }

    pub(super) fn hierarchy_tree_rect(rect: Rect) -> Rect {
        panels::hierarchy_tree_rect(rect)
    }

    pub(super) fn hierarchy_tree_for_state(rect: Rect, state: &EditorWorkbenchState) -> Tree {
        panels::hierarchy_tree_for_state(rect, state)
    }

    pub(super) fn host_panel_tree_for_state(
        panel_id: &str,
        rect: Rect,
        state: &EditorWorkbenchState,
    ) -> Tree {
        panels::host_panel_tree_for_state(panel_id, rect, state)
    }

    pub(super) fn project_filter_rects(rect: Rect) -> Vec<(AssetFilter, Rect)> {
        panels::project_filter_rects(rect)
    }

    pub(super) fn project_filter_tag_for_chip(
        filter: AssetFilter,
        chip: Rect,
        active: bool,
    ) -> CheckableTag {
        panels::project_filter_tag_for_chip(filter, chip, active)
    }

    pub(super) fn project_asset_tiles(
        rect: Rect,
        state: &EditorWorkbenchState,
    ) -> Vec<(EditorAsset, Rect)> {
        panels::project_asset_tiles(rect, state)
    }

    pub(super) fn asset_item_view_for_tile(
        asset: EditorAsset,
        tile: Rect,
        selected: bool,
    ) -> AssetItemView {
        panels::asset_item_view_for_tile(asset, tile, selected)
    }

    pub(super) fn scene_viewport_rect(rect: Rect, state: &EditorWorkbenchState) -> Rect {
        panels::scene_viewport_rect(rect, state)
    }

    pub(super) fn scene_entity_frames(
        rect: Rect,
        entities: &[EditorEntity],
        state: &EditorWorkbenchState,
    ) -> Vec<(EditorEntity, Rect)> {
        panels::scene_entity_frames(rect, entities, state)
    }

    #[cfg(test)]
    pub(super) fn console_input_rect(rect: Rect) -> Rect {
        panels::console_input_rect(rect)
    }
}
