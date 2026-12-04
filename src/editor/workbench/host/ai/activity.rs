//! 宿主计量的请求与工具执行投影；UI 不生成进度或执行领域操作。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EditorAiPhase {
    #[default]
    Idle,
    Connecting,
    WaitingForResponse,
    Thinking,
    Generating,
    ReceivingToolCalls,
    WaitingForApproval,
    ExecutingTools,
    ReviewingTools,
    Completed,
    Cancelled,
    Failed,
    Incomplete,
    WaitingForResponseBody,
    ReceivingResponse,
}

/// 时间、字符、令牌和工具数量均为宿主提供的实际值，不推测总时长。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorAiActivity {
    pub phase: EditorAiPhase,
    pub detail: String,
    pub elapsed_ms: u64,
    pub first_token_ms: Option<u64>,
    pub received_chars: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    /// 整个用户请求的模型尝试次数，包括失败；不是已计费次数。
    #[serde(default)]
    pub model_requests: u32,
    /// 其中真正收到服务用量报告的请求数，0不表示免费。
    #[serde(default)]
    pub usage_reported_requests: u32,
    /// 去重后全部模型请求的JSON字节，供上下文成本优化测量。
    #[serde(default)]
    pub total_request_bytes: u64,
    pub completed_tools: u32,
    pub total_tools: u32,
    /// 提供方当前请求的实际计量；工具续写从新请求开始，不混用整段会话耗时。
    #[serde(default)]
    pub provider_elapsed_ms: Option<u64>,
    #[serde(default)]
    pub request_bytes: u64,
    #[serde(default)]
    pub request_tool_count: u32,
    #[serde(default)]
    pub response_bytes: u64,
    #[serde(default)]
    pub idle_timeout_ms: u64,
    #[serde(default)]
    pub first_headers_ms: Option<u64>,
    #[serde(default)]
    pub first_response_byte_ms: Option<u64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EditorAiToolState {
    #[default]
    Queued,
    WaitingForApproval,
    Running,
    Succeeded,
    Failed,
    Rejected,
}

/// 一个工具调用的只读执行状态；批准动作仍由原宿主命令处理。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorAiToolActivity {
    pub id: String,
    pub title: String,
    pub detail: String,
    pub status: EditorAiToolState,
    #[serde(default)]
    pub arguments: String,
    #[serde(default)]
    pub result_message_id: Option<String>,
    #[serde(default)]
    pub risk: String,
    #[serde(default)]
    pub before_revision: Option<u64>,
    #[serde(default)]
    pub after_revision: Option<u64>,
    #[serde(default)]
    pub historical: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EditorAiSuggestionKind {
    Agent,
    Skill,
    Tool,
    Entity,
    Asset,
}

/// 宿主注册项和原编辑器投影产生的补全，不伪造可用工具或技能。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorAiSuggestion {
    pub kind: EditorAiSuggestionKind,
    pub id: String,
    pub label: String,
    pub description: String,
    pub insert_text: String,
}
