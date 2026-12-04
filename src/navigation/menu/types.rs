//! 菜单配置及公开条目模型。
use crate::core::SemanticIcon;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct MenuConfig {
    pub mode: MenuMode,
    pub theme: MenuTheme,
    pub selectable: bool,
    pub item_height: f32,
    pub dropdown_width: f32,
}

impl Default for MenuConfig {
    fn default() -> Self {
        Self {
            mode: MenuMode::Vertical,
            theme: MenuTheme::Auto,
            selectable: true,
            item_height: 32.0,
            dropdown_width: 184.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MenuMode {
    Vertical,
    Horizontal,
    Inline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MenuTheme {
    /// 跟随当前全局主题。
    Auto,
    Light,
    Dark,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuItem {
    pub key: String,
    pub label: String,
    /// 可选语义图标；无图标菜单保持原有布局。
    pub icon: Option<SemanticIcon>,
    /// 展示实际宿主绑定；菜单本身不解释或注册快捷键。
    pub shortcut: Option<String>,
    pub disabled: bool,
    /// 分隔项不参与选择或命令派发。
    #[serde(default)]
    pub separator: bool,
    #[serde(default)]
    pub danger: bool,
    #[serde(default)]
    pub checked: bool,
    pub width: Option<f32>,
    pub children: Vec<MenuItem>,
}

#[derive(Debug, Clone)]
pub struct SubMenu {
    pub key: String,
    pub title: String,
    pub children: Vec<MenuItem>,
}

#[derive(Debug, Clone)]
pub struct MenuItemGroup {
    pub title: String,
    pub children: Vec<MenuItem>,
}

impl MenuItem {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            disabled: false,
            separator: false,
            danger: false,
            checked: false,
            width: None,
            children: Vec::new(),
        }
    }

    /// 插入无命令身份的视觉分隔线。
    pub fn separator() -> Self {
        let mut item = Self::new("", "");
        item.separator = true;
        item.disabled = true;
        item
    }

    /// 使用主题危险操作颜色，不改变宿主命令。
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// 显示真实宿主状态的勾选标记，控件不自行切换业务状态。
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// 设置语义图标，图标颜色跟随菜单文本的启用状态。
    pub fn icon(mut self, icon: SemanticIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// 设置右侧快捷键提示，保持命令身份与整行命中不变。
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn children(mut self, children: Vec<MenuItem>) -> Self {
        self.children = children;
        self
    }

    pub fn with_children(mut self, children: Vec<MenuItem>) -> Self {
        self.children = children;
        self
    }
}
