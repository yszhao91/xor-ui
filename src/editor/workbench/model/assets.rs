//! 项目面板的展示筛选语义。

use super::super::EditorAssetKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::editor::workbench) enum AssetFilter {
    All,
    Mesh,
    Material,
    Texture,
    Audio,
    Prefab,
    Script,
    Animation,
}

impl AssetFilter {
    /// 面板文案本地化，筛选行为继续使用类型化身份。
    pub(in crate::editor::workbench) fn display_label(self) -> String {
        let key = match self {
            Self::All => "editor.filter_all",
            Self::Mesh => "editor.filter_mesh",
            Self::Material => "editor.filter_material",
            Self::Texture => "editor.filter_texture",
            Self::Audio => "editor.filter_audio",
            Self::Prefab => "editor.filter_prefab",
            Self::Script => "editor.filter_script",
            Self::Animation => "editor.filter_animation",
        };
        crate::t(key)
    }

    pub(in crate::editor::workbench) fn matches(self, kind: EditorAssetKind) -> bool {
        match self {
            Self::All => true,
            Self::Mesh => kind == EditorAssetKind::Model,
            Self::Material => kind == EditorAssetKind::Material,
            Self::Texture => kind == EditorAssetKind::Texture,
            Self::Audio => kind == EditorAssetKind::Audio,
            Self::Prefab => kind == EditorAssetKind::Prefab,
            Self::Script => kind == EditorAssetKind::Script,
            Self::Animation => kind == EditorAssetKind::Animation,
        }
    }

    pub(in crate::editor::workbench) fn all() -> [Self; 8] {
        [
            Self::All,
            Self::Mesh,
            Self::Material,
            Self::Texture,
            Self::Audio,
            Self::Prefab,
            Self::Script,
            Self::Animation,
        ]
    }
}
