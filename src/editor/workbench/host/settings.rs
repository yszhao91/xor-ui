//! 项目设置与编辑器设置的中立数据模型。

use serde::{Deserialize, Serialize};
mod configuration;
mod tool_groups;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EditorSettingKind {
    Project,
    Editor,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum EditorSettingValue {
    Bool(bool),
    Number(f64),
    Text(String),
    Choice {
        selected: String,
        options: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditorSettingField {
    pub key: String,
    pub label: String,
    pub description: String,
    pub value: EditorSettingValue,
    pub default_value: EditorSettingValue,
    pub read_only: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditorSettingsSection {
    pub key: String,
    pub label: String,
    pub fields: Vec<EditorSettingField>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditorSettingsModel {
    pub kind: EditorSettingKind,
    pub revision: u64,
    pub sections: Vec<EditorSettingsSection>,
    /// 未安装插件的配置值原样保留，不解释、不执行，也不丢弃。
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub extra_values: std::collections::BTreeMap<String, serde_json::Value>,
}

impl EditorSettingsModel {
    pub fn new(kind: EditorSettingKind) -> Self {
        Self {
            kind,
            revision: 0,
            sections: Vec::new(),
            extra_values: Default::default(),
        }
    }
}
