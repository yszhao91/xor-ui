//! 场景宿主交换所需的领域无关数据模型。

use xor_ui::InspectorDocument;

use crate::editor::workbench::EditorEntity;

/// 宿主提交给工作台的实体层级、选择与 Inspector 文档快照。
#[derive(Debug, Clone)]
pub struct EditorSceneModel {
    pub entities: Vec<EditorEntity>,
    pub selected_entity_ids: Vec<String>,
    pub inspector_documents: Vec<InspectorDocument>,
}

impl EditorSceneModel {
    pub fn new(entities: Vec<EditorEntity>, inspector_documents: Vec<InspectorDocument>) -> Self {
        Self {
            entities,
            selected_entity_ids: Vec::new(),
            inspector_documents,
        }
    }

    pub fn selected(mut self, entity_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.selected_entity_ids = entity_ids.into_iter().map(Into::into).collect();
        self
    }
}

/// 三个独立数据域的单调 revision，防止后台旧结果覆盖新 UI 状态。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EditorSceneRevisions {
    pub hierarchy: u64,
    pub documents: u64,
    pub selection: u64,
}

/// 层级既可首次完整安装，也可按实体 ID 做小范围增删改。
#[derive(Debug, Clone)]
pub enum EditorHierarchyPatch {
    Replace(Vec<EditorEntity>),
    Delta {
        added: Vec<EditorEntity>,
        updated: Vec<EditorEntity>,
        removed_entity_ids: Vec<String>,
    },
}

/// Inspector 文档增量；只创建或同步明确列出的实体 Inspector。
#[derive(Debug, Clone, Default)]
pub struct EditorInspectorDocumentsPatch {
    pub upsert: Vec<InspectorDocument>,
    pub removed_entity_ids: Vec<String>,
}

/// 选区增量可携带当前选区专属 overlay；带独立文档的非层级 ID 作为瞬态子对象。
#[derive(Debug, Clone, Default)]
pub struct EditorSelectionPatch {
    pub selected_entity_ids: Vec<String>,
    pub primary_entity_id: Option<String>,
    pub inspector_documents: Vec<InspectorDocument>,
}

/// 宿主按数据域独立发布的场景增量。
#[derive(Debug, Clone, Default)]
pub struct EditorScenePatch {
    pub revisions: EditorSceneRevisions,
    pub hierarchy: Option<EditorHierarchyPatch>,
    pub inspector_documents: Option<EditorInspectorDocumentsPatch>,
    pub selection: Option<EditorSelectionPatch>,
}

impl EditorScenePatch {
    pub fn new(revisions: EditorSceneRevisions) -> Self {
        Self {
            revisions,
            ..Self::default()
        }
    }
}
