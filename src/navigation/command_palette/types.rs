//! 通用命令面板按原职责拆分，沿同一业务状态。
use super::*;

/// 应用注入的命令描述，不包含任何编辑器或领域模型类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandPaletteItem {
    pub action_id: String,
    pub label: String,
    /// 原命令的完整操作提示；缺省时显示短标题。
    pub tooltip: Option<String>,
    pub group: String,
    /// 稳定工具组身份与默认呈现；显示分组仍来自group。
    pub group_id: Option<String>,
    pub group_style: crate::ToolbarGroupStyle,
    pub keywords: Vec<String>,
    pub shortcut: Option<String>,
    pub icon: Option<SemanticIcon>,
    pub disabled: bool,
}

impl CommandPaletteItem {
    pub fn new(action_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            action_id: action_id.into(),
            label: label.into(),
            tooltip: None,
            group: String::new(),
            group_id: None,
            group_style: crate::ToolbarGroupStyle::IconAndText,
            keywords: Vec::new(),
            shortcut: None,
            icon: None,
            disabled: false,
        }
    }

    /// 保留领域命令的完整操作提示，避免菜单去重后丢失交互说明。
    pub fn tooltip(mut self, value: impl Into<String>) -> Self {
        self.tooltip = Some(value.into());
        self
    }
    /// 未提供详细提示时复用短标题；Shelf与Ribbon共用此回退合同。
    pub fn tooltip_text(&self) -> &str {
        self.tooltip
            .as_deref()
            .filter(|value| !value.is_empty())
            .unwrap_or(&self.label)
    }

    pub fn group(mut self, value: impl Into<String>) -> Self {
        self.group = value.into();
        self
    }
    /// 领域/插件为整个组声明身份和默认风格；成员只消费组最终配置。
    pub fn tool_group(
        mut self,
        id: impl Into<String>,
        label: impl Into<String>,
        style: crate::ToolbarGroupStyle,
    ) -> Self {
        self.group_id = Some(id.into());
        self.group = label.into();
        self.group_style = style;
        self
    }
    pub fn group_key(&self) -> String {
        self.group_id
            .as_deref()
            .filter(|id| !id.trim().is_empty())
            .map_or_else(|| format!("legacy:{}", self.group), str::to_owned)
    }
    pub fn group_id(mut self, id: impl Into<String>) -> Self {
        self.group_id = Some(id.into());
        self
    }
    pub fn keywords(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords = values.into_iter().map(Into::into).collect();
        self
    }
    pub fn shortcut(mut self, value: impl Into<String>) -> Self {
        self.shortcut = Some(value.into());
        self
    }
    pub fn icon(mut self, value: SemanticIcon) -> Self {
        self.icon = Some(value);
        self
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
}

#[derive(Debug, Clone)]
pub struct CommandPaletteConfig {
    pub width: f32,
    pub row_height: f32,
    pub maximum_visible_results: usize,
    pub placeholder: String,
}

impl Default for CommandPaletteConfig {
    fn default() -> Self {
        Self {
            width: 560.0,
            row_height: 36.0,
            maximum_visible_results: 10,
            placeholder: "搜索命令".into(),
        }
    }
}
