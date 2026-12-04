//! AI 工作台与宿主之间的中立视图模型。
use serde::{Deserialize, Serialize};
#[path = "ai/activity.rs"]
mod activity;
#[path = "ai/conversations.rs"]
mod conversations;
#[path = "ai/shared_suggestions.rs"]
mod shared_suggestions;
pub use activity::{
    EditorAiActivity, EditorAiPhase, EditorAiSuggestion, EditorAiSuggestionKind,
    EditorAiToolActivity, EditorAiToolState,
};
pub use conversations::EditorAiConversationSummary;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EditorAiRole {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorAiMessage {
    pub id: String,
    pub role: EditorAiRole,
    pub text: String,
    #[serde(default)]
    pub revision: u64,
    #[serde(default)]
    pub streaming: bool,
    #[serde(default)]
    pub incomplete: bool,
    /// 仅标识模型服务公开返回的思考文本，与最终回答分开呈现。
    #[serde(default)]
    pub reasoning: bool,
    /// 本轮回答关联的真实工具调用标识；UI只据此定位原工具状态，不拥有执行权。
    #[serde(default)]
    pub tool_call_ids: Vec<String>,
}

impl EditorAiMessage {
    pub fn new(id: impl Into<String>, role: EditorAiRole, text: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            role,
            text: text.into(),
            revision: 0,
            streaming: false,
            incomplete: false,
            reasoning: false,
            tool_call_ids: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorAiProposal {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub risk: String,
    pub approved: bool,
    #[serde(default)]
    pub tool_call_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorAiModel {
    pub provider_label: String,
    pub status: String,
    pub context_summary: String,
    pub messages: Vec<EditorAiMessage>,
    pub proposals: Vec<EditorAiProposal>,
    pub busy: bool,
    #[serde(default)]
    pub activity: EditorAiActivity,
    #[serde(default)]
    pub tools: Vec<EditorAiToolActivity>,
    #[serde(default)]
    pub can_continue: bool,
    /// 宿主换代才替换的不可变轻量目录；每帧发布不复制所有建议字符串。
    #[serde(default, with = "shared_suggestions")]
    pub composer_catalog: std::sync::Arc<[EditorAiSuggestion]>,
    #[serde(default)]
    pub conversation_id: String,
    #[serde(default)]
    pub conversation_title: String,
    #[serde(default)]
    pub conversations: Vec<EditorAiConversationSummary>,
    #[serde(default)]
    pub active_agent_id: String,
    #[serde(default)]
    pub active_agent_title: String,
    #[serde(default)]
    pub model_label: String,
    #[serde(default)]
    pub draft: String,
    #[serde(default)]
    pub history_busy: bool,
    #[serde(default)]
    pub history_error: Option<String>,
}

impl Default for EditorAiModel {
    fn default() -> Self {
        Self {
            provider_label: "未配置模型提供方".to_string(),
            status: "协议与工具目录已就绪".to_string(),
            context_summary: "等待宿主同步编辑器上下文".to_string(),
            messages: vec![EditorAiMessage::new(
                "welcome",
                EditorAiRole::System,
                "AI 可读取当前选择、场景、资源、渲染、模块、构建与诊断上下文；高风险修改必须先确认。",
            )],
            proposals: Vec::new(),
            busy: false,
            activity: Default::default(),
            tools: Vec::new(),
            can_continue: false,
            composer_catalog: Default::default(),
            conversation_id: String::new(),
            conversation_title: "新会话".into(),
            conversations: Vec::new(),
            active_agent_id: "general".into(),
            active_agent_title: "通用助手".into(),
            model_label: String::new(),
            draft: String::new(),
            history_busy: false,
            history_error: None,
        }
    }
}

impl super::EditorWorkbench {
    /// 仅在切换/退出边界读取原输入控件；不为每次按键复制草稿。
    pub fn ai_input_draft(&self) -> String {
        self.read_state(|state| state.ai_input.value().to_string())
    }
    /// 同步原宿主会话；正文和目录仍只有这一份宿主权威快照。
    pub fn set_ai_model(&self, model: EditorAiModel) -> bool {
        self.with_state(|state| {
            if state.ai_model == model {
                return false;
            }
            state.ai_composer.catalog_dirty |=
                !std::sync::Arc::ptr_eq(&state.ai_model.composer_catalog, &model.composer_catalog)
                    && state.ai_model.composer_catalog != model.composer_catalog;
            state.ai_model = model;
            true
        })
    }
}
