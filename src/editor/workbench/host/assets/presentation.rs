//! 项目浏览器与引用选择器共同投影原资产目录，不重复解释类型/预览/状态。
use super::*;
use xor_ui::{AssetItem, AssetType};

impl EditorAssetKind {
    pub(in crate::editor::workbench) fn ui_type(self) -> AssetType {
        match self {
            Self::Model => AssetType::Model,
            Self::Material => AssetType::Material,
            Self::Texture => AssetType::Image,
            Self::Audio => AssetType::Audio,
            Self::Script => AssetType::Script,
            Self::Prefab => AssetType::Prefab,
            Self::Animation => AssetType::Animation,
            Self::Scene => AssetType::Scene,
            Self::Data => AssetType::Data,
            Self::Other => AssetType::All,
        }
    }
}

impl EditorAsset {
    pub(in crate::editor::workbench) fn into_ui_item(self) -> AssetItem {
        let kind = self.kind.ui_type();
        let status = xor_ui::t(match &self.status {
            EditorAssetStatus::Direct => "asset.status.direct",
            EditorAssetStatus::Pending => "asset.status.pending",
            EditorAssetStatus::Ready => "asset.status.ready",
            EditorAssetStatus::Stale => "asset.status.stale",
            EditorAssetStatus::Unsupported => "asset.status.unsupported",
            EditorAssetStatus::Failed(_) => "asset.status.failed",
        });
        let mut details = vec![kind.display_name()];
        if !self.detail.is_empty() {
            details.push(self.detail);
        }
        details.push(status.clone());
        if self.dependency_count > 0 {
            details.push(format!(
                "{} {}",
                self.dependency_count,
                xor_ui::t("asset.dependencies")
            ));
        }
        let mut item = AssetItem::new(self.id, self.name, self.path, kind);
        item.metadata.insert("detail".into(), details.join(" · "));
        item.metadata.insert("status".into(), status);
        item.preview = self.thumbnail;
        item
    }
}
