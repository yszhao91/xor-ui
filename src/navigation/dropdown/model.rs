//! 下拉菜单公开配置和序列化项；原字段、枚举及构造路径保留。
use crate::SemanticIcon;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct DropdownConfig {
    pub trigger: DropdownTrigger,
    pub placement: DropdownPlacement,
    pub menu_width: f32,
    pub item_height: f32,
}

impl Default for DropdownConfig {
    fn default() -> Self {
        Self {
            trigger: DropdownTrigger::Hover,
            placement: DropdownPlacement::BottomLeft,
            menu_width: 180.0,
            item_height: 30.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropdownItem {
    pub key: String,
    pub label: String,
    pub disabled: bool,
    pub danger: bool,
    pub icon: Option<SemanticIcon>,
    pub children: Vec<DropdownItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DropdownTrigger {
    Click,
    Hover,
    ContextMenu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DropdownPlacement {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl DropdownItem {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            disabled: false,
            danger: false,
            icon: None,
            children: Vec::new(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn icon(mut self, icon: SemanticIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn children(mut self, children: Vec<DropdownItem>) -> Self {
        self.children = children;
        self
    }
}
