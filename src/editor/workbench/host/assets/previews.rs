//! 只发布宿主生成的真实图片；UI不拥有离屏渲染器、资源发现或作者操作。
use super::*;
use crate::editor::workbench::state::EditorWorkbenchState;

pub(super) fn rebuild_index(state: &mut EditorWorkbenchState) {
    state.asset_previews = std::sync::Arc::new(
        state
            .assets
            .iter()
            .filter_map(|asset| {
                asset
                    .thumbnail
                    .as_ref()
                    .map(|preview| (asset.id.clone(), preview.clone()))
            })
            .collect(),
    );
    // 全会话借同一当前快照，避免隐藏Inspector永久保留被预览缓存逐出的旧RGBA。
    for inspector in state.entity_inspectors.values_mut() {
        inspector.set_asset_previews(state.asset_previews.clone());
    }
}
impl EditorWorkbench {
    /// 选择器浏览优先，随后当前项目项和可见字段；宿主只准备这些模型/材质需求。
    pub fn requested_asset_preview_ids(&self) -> Vec<String> {
        let active = self.dock_layout.get_active_panel_rects();
        let inspector_visible = active.iter().any(|(id, _)| id == "inspector");
        let project_visible = active.iter().any(|(id, _)| id == "project");
        self.read_state(|state| {
            let mut candidates = Vec::new();
            for (key, _) in &active {
                if let Some(path) = key.strip_prefix("resource:")
                    && let Some(asset) =
                        crate::editor::workbench::project_browser::grid::asset_for_path(state, path)
                {
                    candidates.push(asset.id.clone());
                }
            }
            if self.asset_picker.is_open()
                && let Some(id) = self.asset_picker.selected_asset_id()
            {
                candidates.push(id.to_owned());
            }
            if project_visible && let Some(id) = &state.selected_asset_id {
                candidates.push(id.clone());
            }
            if state.project_browser.catalog
                && let Some((_, rect)) = active.iter().find(|(key, _)| key == "project")
            {
                for (asset, _) in Self::project_asset_tiles(Self::dock_content_rect(*rect), state) {
                    candidates.push(asset.id);
                }
            }
            if project_visible
                && !state.project_browser.catalog
                && state.project_browser.enabled
                && let Some(asset) =
                    crate::editor::workbench::project_browser::selected_asset(state)
            {
                candidates.push(asset.id.clone());
            }
            if state.project_browser.enabled
                && !state.project_browser.catalog
                && let Some((_, rect)) = active.iter().find(|(id, _)| id == "project")
            {
                let body = crate::editor::workbench::project_browser::rendering::body_rect(
                    Self::dock_content_rect(*rect),
                    true,
                );
                for (entry, _) in crate::editor::workbench::project_browser::grid::tiles(
                    body,
                    &state.project_browser,
                ) {
                    if let Some(asset) =
                        crate::editor::workbench::project_browser::grid::asset_for_path(
                            state,
                            &entry.path,
                        )
                    {
                        candidates.push(asset.id.clone());
                    }
                }
            }
            if inspector_visible && state.has_inspector_content() {
                candidates.extend(
                    state
                        .selected_inspector()
                        .property_grid()
                        .visible_asset_references()
                        .into_iter()
                        .filter_map(|reference| reference.id.clone()),
                );
            }
            let mut seen = HashSet::new();
            candidates
                .into_iter()
                .filter(|id| seen.insert(id.clone()))
                .filter(|id| {
                    state.assets.iter().any(|asset| {
                        asset.id == *id
                            && (matches!(
                                asset.kind,
                                EditorAssetKind::Model | EditorAssetKind::Material
                            ) || (state.project_browser.enabled
                                && asset.kind == EditorAssetKind::Texture
                                && asset.thumbnail.is_none()))
                            && matches!(
                                asset.status,
                                EditorAssetStatus::Ready
                                    | EditorAssetStatus::Direct
                                    | EditorAssetStatus::Pending
                                    | EditorAssetStatus::Stale
                            )
                    })
                })
                // 先限定可驻留范围，再跳过已有像素。大网格的下一批才不会被首行挡住。
                .take(32)
                .filter(|id| !state.asset_previews.contains_key(id))
                .take(8)
                .collect()
        })
    }

    /// 有界缓存发布和逐出都更新同源目录，滚动、选择、作者历史及场景脏状态不变。
    pub fn publish_asset_previews(
        &self,
        previews: impl IntoIterator<Item = (String, Option<AssetPreview>)>,
    ) -> bool {
        self.with_state(|state| {
            let mut changed = false;
            for (id, preview) in previews {
                let Some(asset) = state.assets.iter_mut().find(|asset| {
                    asset.id == id
                        && matches!(
                            asset.kind,
                            EditorAssetKind::Model
                                | EditorAssetKind::Material
                                | EditorAssetKind::Texture
                        )
                }) else {
                    continue;
                };
                if preview.is_some()
                    && matches!(
                        asset.status,
                        EditorAssetStatus::Failed(_) | EditorAssetStatus::Unsupported
                    )
                {
                    continue;
                }
                if let (Some(old), Some(new)) = (&asset.thumbnail, &preview)
                    && std::sync::Arc::ptr_eq(&old.rgba8, &new.rgba8)
                    && (old.width, old.height) == (new.width, new.height)
                {
                    continue;
                }
                if asset.thumbnail != preview {
                    asset.thumbnail = preview;
                    changed = true;
                }
            }
            if changed {
                state.asset_catalog_revision = state.asset_catalog_revision.wrapping_add(1);
                rebuild_index(state);
            }
            changed
        })
    }
}
