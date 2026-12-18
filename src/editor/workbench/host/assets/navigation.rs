//! 资源定位及拖放只绑定原目录和属性身份，不另建资源或历史状态。
use super::*;
use xor_ui::AssetPickerResult;

impl EditorWorkbench {
    /// 定位清除展示筛选、选中真实资源并滚到该项，原引用不变。
    pub fn locate_asset_reference(&mut self, reference: &AssetReference) -> bool {
        let Some(id) = reference.id.as_deref() else {
            return false;
        };
        if self.profile.persistent_toolbar()
            && self.read_state(|s| {
                s.project_browser.enabled
                    && s.assets
                        .iter()
                        .any(|a| a.id == id && a.kind.inspector_type() == reference.asset_type)
            })
        {
            self.show_asset_catalog(false);
        }
        let columns = self
            .project_content_rect()
            .map(super::super::super::layout::project_tile_columns)
            .unwrap_or(1)
            .max(1);
        let found = self.with_state(|state| {
            if !state
                .assets
                .iter()
                .any(|a| a.id == id && a.kind.inspector_type() == reference.asset_type)
            {
                return false;
            }
            state.project_directory.set_value("");
            state.refresh_asset_directory();
            state.project_search.set_value("");
            state.refresh_asset_search_query();
            state.apply_asset_filter(super::super::super::model::AssetFilter::All);
            state.select_asset(id);
            if let Some(index) = state
                .visible_asset_indices
                .iter()
                .position(|i| state.assets[*i].id == id)
            {
                state.asset_scroll_row = index / columns;
            }
            true
        });
        if found {
            self.activate_panel_tab("project");
        }
        found
    }

    pub(in crate::editor::workbench) fn assign_asset_drop_to_property(
        &self,
        id: &str,
        point: xor_ui::Point,
    ) -> bool {
        let snapshot = self.read_state(|state| {
            let request = state
                .selected_inspector()
                .asset_request_at_world_point(point)?;
            Some((request, state.asset_root_path.clone()))
        });
        let Some((request, root)) = snapshot else {
            return false;
        };
        self.commit_asset_picker_result(&request, &root, AssetPickerResult::Selected(id.to_owned()))
    }
}
