//! 历史列表仅来自真实持久化所有者，不表示后台任务或工具授权。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorAiConversationSummary {
    pub id: String,
    pub title: String,
    pub updated_unix_ms: u64,
    pub message_count: u32,
}
