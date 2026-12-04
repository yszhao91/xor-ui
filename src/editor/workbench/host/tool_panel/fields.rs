//! 工具面板字段与值类型。

use super::EditorToolValueId;

/// 可跨帧保留并随动作提交给宿主的类型化值。
#[derive(Debug, Clone, PartialEq)]
pub enum EditorToolValue {
    Text(String),
    Number(f64),
    Enumeration(String),
    Boolean(bool),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EditorToolTextField {
    pub placeholder: String,
    pub multiline: bool,
    pub password: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EditorToolNumberField {
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub step: Option<f64>,
    pub precision: u8,
    pub suffix: String,
}

impl Default for EditorToolNumberField {
    fn default() -> Self {
        Self {
            minimum: None,
            maximum: None,
            step: None,
            precision: 3,
            suffix: String::new(),
        }
    }
}

/// 枚举字段使用稳定 value，显示文本可以独立本地化。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorToolEnumOption {
    pub value: String,
    pub label: String,
    pub description: String,
    pub enabled: bool,
}

impl EditorToolEnumOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: String::new(),
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EditorToolEnumField {
    pub options: Vec<EditorToolEnumOption>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EditorToolFieldKind {
    Text(EditorToolTextField),
    Number(EditorToolNumberField),
    Enumeration(EditorToolEnumField),
    Boolean,
}

impl EditorToolFieldKind {
    pub(crate) fn accepts(&self, value: &EditorToolValue) -> bool {
        matches!(
            (self, value),
            (Self::Text(_), EditorToolValue::Text(_))
                | (Self::Number(_), EditorToolValue::Number(_))
                | (Self::Enumeration(_), EditorToolValue::Enumeration(_))
                | (Self::Boolean, EditorToolValue::Boolean(_))
        )
    }
}

/// 单个 retained-mode 字段。`value` 为 `None` 表示未设置。
#[derive(Debug, Clone, PartialEq)]
pub struct EditorToolField {
    pub id: EditorToolValueId,
    pub label: String,
    pub description: String,
    pub kind: EditorToolFieldKind,
    pub value: Option<EditorToolValue>,
    pub required: bool,
    pub enabled: bool,
    pub visible: bool,
}

impl EditorToolField {
    pub fn new(
        id: impl Into<EditorToolValueId>,
        label: impl Into<String>,
        kind: EditorToolFieldKind,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: String::new(),
            kind,
            value: None,
            required: false,
            enabled: true,
            visible: true,
        }
    }

    pub fn with_value(mut self, value: EditorToolValue) -> Self {
        self.value = Some(value);
        self
    }
}
