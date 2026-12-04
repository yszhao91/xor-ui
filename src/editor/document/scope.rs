//! Inspector的显示/回执作用域；工具ID是不透明的宿主身份，不解释业务代次。
use serde::{Deserialize, Serialize};

/// Tool与真实选区分别绑定；缺省Selection保持旧序列化兼容。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum InspectorDocumentScope {
    #[default]
    Selection,
    Tool {
        id: String,
        title: String,
    },
}
impl InspectorDocumentScope {
    /// 默认选择文档不额外输出作用域字段，保持旧JSON字节形状。
    pub fn is_selection(&self) -> bool {
        matches!(self, Self::Selection)
    }
    pub(crate) fn valid(&self) -> bool {
        match self {
            Self::Selection => true,
            Self::Tool { id, title } => !id.trim().is_empty() && !title.trim().is_empty(),
        }
    }
    pub(crate) fn tool_title(&self) -> Option<&str> {
        match self {
            Self::Tool { title, .. } => Some(title),
            Self::Selection => None,
        }
    }
}
#[cfg(test)]
mod tests;
