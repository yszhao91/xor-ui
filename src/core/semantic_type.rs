use crate::core::color_type::{ComponentColor, SemanticColor};
use serde::{Deserialize, Serialize};

/// 语义化类型
/// 用于表示组件的语义状态（成功、警告、错误等）
/// 统一所有组件的语义类型，避免重复定义 AlertType, MessageType 等
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SemanticType {
    /// 默认状态
    #[default]
    Default,
    /// 主要/强调状态
    Primary,
    /// 成功状态
    Success,
    /// 信息状态
    Info,
    /// 警告状态
    Warning,
    /// 错误/危险状态
    Error,
}

impl SemanticType {
    /// 转换为 SemanticColor
    pub fn to_semantic_color(&self) -> SemanticColor {
        match self {
            SemanticType::Default => SemanticColor::Default,
            SemanticType::Primary => SemanticColor::Primary,
            SemanticType::Success => SemanticColor::Success,
            SemanticType::Info => SemanticColor::Info,
            SemanticType::Warning => SemanticColor::Warning,
            SemanticType::Error => SemanticColor::Error,
        }
    }

    /// 转换为 ComponentColor
    pub fn to_component_color(&self) -> ComponentColor {
        ComponentColor::Semantic(self.to_semantic_color())
    }
}

// 便捷构造方法
impl SemanticType {
    pub fn primary() -> Self {
        SemanticType::Primary
    }

    pub fn success() -> Self {
        SemanticType::Success
    }

    pub fn info() -> Self {
        SemanticType::Info
    }

    pub fn warning() -> Self {
        SemanticType::Warning
    }

    pub fn error() -> Self {
        SemanticType::Error
    }

    /// 别名：danger（Ant Design 命名习惯）
    pub fn danger() -> Self {
        SemanticType::Error
    }
}
