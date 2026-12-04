//! 项目资产筛选与选择状态。

use std::collections::HashMap;

use xor_ui::core::Point;

use super::super::EditorAsset;
use super::super::model::AssetFilter;
use super::EditorWorkbenchState;

#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct AssetDragState {
    pub(in crate::editor::workbench) asset_id: String,
    pub(in crate::editor::workbench) start: Point,
    pub(in crate::editor::workbench) current: Point,
    pub(in crate::editor::workbench) active: bool,
}

impl EditorWorkbenchState {
    fn asset_matches(&self, asset: &EditorAsset) -> bool {
        self.asset_filter.matches(asset.kind)
            && (self.asset_directory.is_empty() || asset.path == self.asset_directory)
            && (self.asset_search_query.is_empty()
                || self
                    .asset_search_index
                    .get(&asset.id)
                    .is_some_and(|text| text.contains(&self.asset_search_query)))
    }

    pub(in crate::editor::workbench) fn rebuild_visible_assets(&mut self) {
        self.visible_asset_indices = self
            .assets
            .iter()
            .enumerate()
            .filter_map(|(index, asset)| self.asset_matches(asset).then_some(index))
            .collect();
    }

    pub(in crate::editor::workbench) fn rebuild_asset_catalog_index(&mut self) {
        self.project_directory.config.options = crate::general::asset_directory::directory_options(
            self.assets.iter().map(|a| a.path.clone()),
        );
        self.project_directory.config.show_search = self.project_directory.config.options.len() > 8;
        if !self.asset_directory.is_empty()
            && !self.assets.iter().any(|a| a.path == self.asset_directory)
        {
            self.asset_directory.clear();
            self.project_directory.set_value("");
        }
        self.asset_source_index = self
            .assets
            .iter()
            .enumerate()
            .map(|(i, a)| (a.source_path.replace('\\', "/"), i))
            .collect();
        self.asset_search_index = build_asset_search_index(&self.assets);
        self.rebuild_visible_assets();
    }

    pub(in crate::editor::workbench) fn refresh_asset_search_query(&mut self) -> bool {
        let query = self.project_search.value().trim().to_lowercase();
        if query == self.asset_search_query {
            return false;
        }
        self.asset_search_query = query;
        self.asset_scroll_row = 0;
        self.rebuild_visible_assets();
        self.normalize_asset_selection();
        true
    }

    pub(in crate::editor::workbench) fn refresh_asset_directory(&mut self) -> bool {
        let directory = self
            .project_directory
            .selected_value()
            .unwrap_or("")
            .to_owned();
        if directory == self.asset_directory {
            return false;
        }
        self.asset_directory = directory;
        self.asset_scroll_row = 0;
        self.rebuild_visible_assets();
        self.normalize_asset_selection();
        true
    }

    pub(in crate::editor::workbench) fn select_asset(&mut self, asset_id: &str) {
        if self.assets.iter().any(|asset| asset.id == asset_id) {
            self.selected_asset_id = Some(asset_id.to_string());
        }
    }

    pub(in crate::editor::workbench) fn apply_asset_filter(&mut self, filter: AssetFilter) {
        self.asset_filter = filter;
        self.asset_scroll_row = 0;
        self.rebuild_visible_assets();
        self.normalize_asset_selection();
    }

    pub(in crate::editor::workbench) fn set_asset_scroll_row(&mut self, row: usize) {
        self.asset_scroll_row = row;
    }

    pub(in crate::editor::workbench) fn begin_asset_drag(
        &mut self,
        asset_id: String,
        point: Point,
    ) {
        self.asset_drag = Some(AssetDragState {
            asset_id,
            start: point,
            current: point,
            active: false,
        });
    }

    pub(in crate::editor::workbench) fn update_asset_drag(&mut self, point: Point) -> bool {
        let Some(drag) = self.asset_drag.as_mut() else {
            return false;
        };
        drag.current = point;
        let distance = ((point.x - drag.start.x).powi(2) + (point.y - drag.start.y).powi(2)).sqrt();
        let became_active = !drag.active && distance >= 5.0;
        drag.active |= became_active;
        became_active
    }

    pub(in crate::editor::workbench) fn normalize_asset_selection(&mut self) {
        let selected_visible = self.selected_asset_id.as_ref().is_some_and(|selected_id| {
            self.visible_asset_indices
                .iter()
                .filter_map(|index| self.assets.get(*index))
                .any(|asset| asset.id == *selected_id)
        });
        if selected_visible {
            return;
        }
        self.selected_asset_id = self
            .visible_asset_indices
            .iter()
            .find_map(|index| self.assets.get(*index))
            .map(|asset| asset.id.clone());
    }
}

pub(super) fn build_asset_search_index(assets: &[EditorAsset]) -> HashMap<String, String> {
    assets
        .iter()
        .map(|asset| {
            (
                asset.id.clone(),
                format!(
                    "{} {} {} {} {}",
                    asset.name,
                    asset.path,
                    asset.detail,
                    asset.status.label(),
                    asset.source_path
                )
                .to_lowercase(),
            )
        })
        .collect()
}
