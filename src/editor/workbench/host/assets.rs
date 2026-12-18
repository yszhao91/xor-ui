//! 宿主资产目录与编辑器项目面板之间的稳定数据契约。

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use xor_ui::{ApplicationAction, AssetPickerRequest, AssetPreview, AssetReference};

use super::super::EditorWorkbench;

/// 编辑器展示所需的资源语义，不泄漏宿主引擎的资源实现类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EditorAssetKind {
    Model,
    Material,
    Texture,
    Prefab,
    Audio,
    Script,
    Animation,
    Scene,
    Data,
    Other,
}

impl EditorAssetKind {
    pub(in crate::editor::workbench) fn inspector_type(self) -> &'static str {
        match self {
            Self::Model => "Mesh",
            Self::Material => "Material",
            Self::Texture => "Texture",
            Self::Prefab => "Prefab",
            Self::Audio => "Audio",
            Self::Script => "Script",
            Self::Animation => "Animation",
            Self::Scene => "Scene",
            Self::Data => "Data",
            Self::Other => "Asset",
        }
    }
}

/// 资源导入状态的稳定 UI 语义。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorAssetStatus {
    Direct,
    Pending,
    Ready,
    Stale,
    Unsupported,
    Failed(String),
}

impl EditorAssetStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Direct => "Direct",
            Self::Pending => "Pending",
            Self::Ready => "Ready",
            Self::Stale => "Stale",
            Self::Unsupported => "Unsupported",
            Self::Failed(_) => "Failed",
        }
    }
}

/// 项目面板使用的轻量资源记录；资源内容和生命周期仍由宿主管理。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorAsset {
    pub id: String,
    pub name: String,
    pub kind: EditorAssetKind,
    pub path: String,
    pub detail: String,
    pub source_path: String,
    pub status: EditorAssetStatus,
    pub dependency_count: usize,
    pub thumbnail: Option<AssetPreview>,
}

impl EditorAsset {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        kind: EditorAssetKind,
        path: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
            path: path.into(),
            detail: String::new(),
            source_path: String::new(),
            status: EditorAssetStatus::Pending,
            dependency_count: 0,
            thumbnail: None,
        }
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    pub fn with_workflow(
        mut self,
        source_path: impl Into<String>,
        status: EditorAssetStatus,
        dependency_count: usize,
        thumbnail: Option<AssetPreview>,
    ) -> Self {
        self.source_path = source_path.into();
        self.status = status;
        self.dependency_count = dependency_count;
        self.thumbnail = thumbnail;
        self
    }
}

pub const EDITOR_ASSET_DROP_ACTION: &str = "xor-ui/editor-asset-drop";

/// 项目面板拖放到场景画布时提交给宿主的稳定载荷。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditorAssetDropRequest {
    pub asset_id: String,
    pub name: String,
    pub kind: EditorAssetKind,
    pub source_path: String,
    pub scene_position: [f32; 2],
}

impl EditorAssetDropRequest {
    pub(crate) fn into_application_action(self) -> Option<ApplicationAction> {
        serde_json::to_string(&self)
            .ok()
            .map(|payload| ApplicationAction::new(EDITOR_ASSET_DROP_ACTION).with_payload(payload))
    }
}

/// 宿主一次性提交的资产目录快照。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorAssetModel {
    pub root_path: String,
    pub assets: Vec<EditorAsset>,
    pub selected_asset_id: Option<String>,
}

impl EditorAssetModel {
    pub fn new(root_path: impl Into<String>, assets: Vec<EditorAsset>) -> Self {
        Self {
            root_path: root_path.into(),
            assets,
            selected_asset_id: None,
        }
    }

    pub fn selected(mut self, asset_id: impl Into<String>) -> Self {
        self.selected_asset_id = Some(asset_id.into());
        self
    }
}

impl EditorWorkbench {
    /// 原子替换项目面板资产快照；无效标识或重复标识会拒绝整批数据。
    pub fn replace_asset_model(&self, model: EditorAssetModel) -> bool {
        let valid = model.assets.iter().all(|asset| {
            !asset.id.trim().is_empty()
                && !asset.name.trim().is_empty()
                && !asset.path.trim().is_empty()
        });
        let unique_ids = model
            .assets
            .iter()
            .map(|asset| asset.id.as_str())
            .collect::<HashSet<_>>();
        if !valid || unique_ids.len() != model.assets.len() {
            return false;
        }

        self.with_state(|state| {
            let same_project =
                !state.asset_root_path.is_empty() && state.asset_root_path == model.root_path;
            let previous = same_project
                .then(|| state.selected_asset_id.clone())
                .flatten();
            state.asset_root_path = model.root_path;
            state.assets = model.assets;
            state.asset_catalog_revision = state.asset_catalog_revision.wrapping_add(1);
            previews::rebuild_index(state);
            if !same_project {
                state.asset_scroll_row = 0;
            }
            state.rebuild_asset_catalog_index();
            state.selected_inspector_mut();
            state.selected_asset_id = model
                .selected_asset_id
                .or(previous)
                .filter(|id| state.assets.iter().any(|asset| asset.id == *id));
            state.normalize_asset_selection();
        });
        true
    }

    pub fn selected_asset_id(&self) -> Option<String> {
        self.read_state(|state| state.selected_asset_id.clone())
    }

    /// 作者表单选择资产时取得同源目录快照，不猜测第一张匹配纹理。
    pub fn assets_of_kind(&self, kind: EditorAssetKind) -> Vec<EditorAsset> {
        self.read_state(|state| {
            state
                .assets
                .iter()
                .filter(|asset| asset.kind == kind)
                .cloned()
                .collect()
        })
    }

    /// 查询选中资源的展示分类；配方、操作权限和菜单由宿主解释。
    pub fn selected_asset_kind(&self) -> Option<EditorAssetKind> {
        self.read_state(|state| {
            let id = state.selected_asset_id.as_deref()?;
            state
                .assets
                .iter()
                .find(|asset| asset.id == id)
                .map(|asset| asset.kind)
        })
    }

    pub fn selected_asset_source_path(&self) -> Option<String> {
        self.read_state(|state| {
            let selected = state.selected_asset_id.as_deref()?;
            state
                .assets
                .iter()
                .find(|asset| asset.id == selected)
                .map(|asset| asset.source_path.clone())
        })
    }
}

#[cfg(test)]
mod tests;

mod navigation;
mod presentation;
mod previews;
#[cfg(test)]
mod previews_tests;
mod selection;
