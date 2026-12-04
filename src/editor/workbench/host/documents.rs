//! 关卡文档栏的宿主数据合同。

use super::EditorWorkbench;

/// 一个已打开关卡文档的宿主权威摘要。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorSceneDocument {
    pub id: String,
    pub title: String,
    pub path: String,
    pub modified: bool,
}

impl EditorSceneDocument {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        path: impl Into<String>,
        modified: bool,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            path: path.into(),
            modified,
        }
    }
}

/// 多关卡文档栏及最近文件的确定性快照。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EditorSceneDocumentModel {
    pub revision: u64,
    pub active_id: String,
    pub documents: Vec<EditorSceneDocument>,
    pub recent_paths: Vec<String>,
}

impl EditorWorkbench {
    pub fn set_scene_documents(&self, model: EditorSceneDocumentModel) -> bool {
        self.with_state(|state| {
            if state.scene_documents == model {
                return false;
            }
            state.scene_documents = model;
            true
        })
    }
}
