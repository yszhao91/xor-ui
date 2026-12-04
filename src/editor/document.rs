use super::{InspectorEditorKind, InspectorValue};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, error::Error, fmt};

pub const INSPECTOR_SCHEMA_VERSION: u32 = 1;

/// 单个可编辑属性的稳定描述。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InspectorProperty {
    pub id: String,
    pub label: String,
    pub value: InspectorValue,
    pub default_value: Option<InspectorValue>,
    pub editor: InspectorEditorKind,
    pub read_only: bool,
    /// 展示分组不改变属性ID或值；旧文档没有此字段时仍可读取。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<crate::PropertyGridGroup>,
}

impl InspectorProperty {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        value: InspectorValue,
        editor: InspectorEditorKind,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            default_value: Some(value.clone()),
            value,
            editor,
            read_only: false,
            group: None,
        }
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        if read_only {
            self.editor = InspectorEditorKind::Readonly;
        }
        self
    }

    pub fn with_default(mut self, default_value: InspectorValue) -> Self {
        self.default_value = Some(default_value);
        self
    }

    pub fn is_modified(&self) -> bool {
        self.default_value
            .as_ref()
            .is_some_and(|default| default != &self.value)
    }

    pub fn reset(&mut self) -> bool {
        let Some(default) = self.default_value.clone() else {
            return false;
        };
        if self.value == default || self.read_only {
            return false;
        }
        self.value = default;
        true
    }
}

/// Inspector 中一个可删除、可排序的组件分组。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InspectorComponent {
    pub id: String,
    pub title: String,
    pub properties: Vec<InspectorProperty>,
    pub removable: bool,
    pub expanded: bool,
}

impl InspectorComponent {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        properties: Vec<InspectorProperty>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            properties,
            removable: true,
            expanded: true,
        }
    }

    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// 配置组件首次展示时是否展开；宿主后续仍可通过会话状态切换。
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }
}

/// 可持久化的 Inspector 文档。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InspectorDocument {
    pub schema_version: u32,
    /// 选择属性与工具配置分别拥有身份；旧JSON缺省仍为选择。
    #[serde(default, skip_serializing_if = "InspectorDocumentScope::is_selection")]
    pub scope: InspectorDocumentScope,
    pub selected_entity_ids: Vec<String>,
    pub components: Vec<InspectorComponent>,
}

mod operations;
mod scope;
pub use scope::InspectorDocumentScope;

#[derive(Debug)]
pub enum InspectorSerializationError {
    Json(serde_json::Error),
    InvalidScope,
    UnsupportedVersion { expected: u32, actual: u32 },
    DuplicateComponent(String),
    DuplicateProperty { component: String, property: String },
}

impl fmt::Display for InspectorSerializationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidScope => write!(formatter, "Inspector工具作用域身份无效"),
            Self::Json(error) => write!(formatter, "Inspector JSON 无效：{error}"),
            Self::UnsupportedVersion { expected, actual } => {
                write!(
                    formatter,
                    "Inspector 版本不兼容：需要 {expected}，实际 {actual}"
                )
            }
            Self::DuplicateComponent(id) => write!(formatter, "重复组件标识：{id}"),
            Self::DuplicateProperty {
                component,
                property,
            } => write!(formatter, "组件 {component} 中存在重复属性：{property}"),
        }
    }
}

impl Error for InspectorSerializationError {}
