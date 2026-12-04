//! 原事实身份只随唯一hover收据存活；不是附件作者、目录或项目代次表。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::editor::workbench) struct AiContextSource {
    /// 原App共享会话投影；None不能为项目签发资格。
    pub workspace_session_id: Option<String>,
    pub conversation_id: String,
    pub fact: AiContextFact,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::editor::workbench) enum AiContextFact {
    Project,
    Scene {
        document_id: String,
        primary_entity_id: Option<String>,
        selected_entity_ids: Vec<String>,
        mentioned_entity_ids: Vec<String>,
    },
    Asset {
        /// 仅为原资源目录范围，不能用它替代项目会话身份。
        catalog_root: String,
        selected_asset_id: Option<String>,
        mentioned_asset_ids: Vec<String>,
    },
}
