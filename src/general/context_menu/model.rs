//! 通用菜单项描述，布局身份与宿主命令解耦。
use super::*;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ContextMenuItem {
    pub key: String,
    /// 显式命令独立于菜单层级；None 保持父/子键组合。
    pub command: Option<String>,
    pub label: String,
    pub shortcut: Option<String>,
    pub icon: Option<SemanticIcon>,
    pub disabled: bool,
    pub danger: bool,
    pub separator: bool,
    /// 勾选状态由宿主设置，菜单只负责呈现。
    #[serde(default)]
    pub checked: bool,
    pub children: Vec<ContextMenuItem>,
}

impl ContextMenuItem {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            command: None,
            label: label.into(),
            shortcut: None,
            icon: None,
            disabled: false,
            danger: false,
            separator: false,
            checked: false,
            children: Vec::new(),
        }
    }

    pub fn separator() -> Self {
        Self {
            key: String::new(),
            command: None,
            label: String::new(),
            shortcut: None,
            icon: None,
            disabled: true,
            danger: false,
            separator: true,
            checked: false,
            children: Vec::new(),
        }
    }

    pub fn command(mut self, command: impl Into<String>) -> Self {
        self.command = Some(command.into());
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn icon(mut self, icon: SemanticIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// 显示宿主提供的真实开关状态。
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn children(mut self, children: Vec<ContextMenuItem>) -> Self {
        self.children = children;
        self
    }
}
