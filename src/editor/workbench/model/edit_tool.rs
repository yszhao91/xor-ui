//! 编辑模式向工作台贡献的工具描述。

use std::borrow::Cow;

use crate::core::SemanticIcon;

/// 编辑模式贡献给工具栏的宿主命令工具。
#[derive(Debug, Clone, PartialEq)]
pub struct SceneEditToolDescriptor {
    key: Cow<'static, str>,
    group: Cow<'static, str>,
    group_id: Option<Cow<'static, str>>,
    group_style: crate::ToolbarGroupStyle,
    label: Cow<'static, str>,
    tooltip: Cow<'static, str>,
    command_key: Cow<'static, str>,
    icon: SemanticIcon,
    width: f32,
}

impl SceneEditToolDescriptor {
    pub fn new(
        key: impl Into<Cow<'static, str>>,
        label: impl Into<Cow<'static, str>>,
        command_key: impl Into<Cow<'static, str>>,
        icon: SemanticIcon,
    ) -> Self {
        Self {
            key: key.into(),
            group: Cow::Borrowed(""),
            group_id: None,
            group_style: crate::ToolbarGroupStyle::IconAndText,
            label: label.into(),
            tooltip: Cow::Borrowed(""),
            command_key: command_key.into(),
            icon,
            width: 68.0,
        }
    }

    pub fn group(mut self, group: impl Into<Cow<'static, str>>) -> Self {
        self.group = group.into();
        self
    }

    /// 插件为整个工具组提供稳定身份和默认风格；旧group接口仍兼容。
    pub fn tool_group(
        mut self,
        id: impl Into<Cow<'static, str>>,
        label: impl Into<Cow<'static, str>>,
        style: crate::ToolbarGroupStyle,
    ) -> Self {
        self.group_id = Some(id.into());
        self.group = label.into();
        self.group_style = style;
        self
    }
    pub fn group_id(&self) -> Option<&str> {
        self.group_id.as_deref()
    }
    pub fn group_style(&self) -> crate::ToolbarGroupStyle {
        self.group_style
    }
    pub fn tooltip(mut self, tooltip: impl Into<Cow<'static, str>>) -> Self {
        self.tooltip = tooltip.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(28.0);
        self
    }

    pub fn key(&self) -> &str {
        self.key.as_ref()
    }

    pub fn label(&self) -> &str {
        self.label.as_ref()
    }

    pub fn group_label(&self) -> &str {
        self.group.as_ref()
    }

    pub fn tooltip_text(&self) -> &str {
        self.tooltip.as_ref()
    }

    pub fn command_key(&self) -> &str {
        self.command_key.as_ref()
    }

    pub fn icon(&self) -> SemanticIcon {
        self.icon
    }

    pub fn width_value(&self) -> f32 {
        self.width
    }

    pub(in crate::editor::workbench) fn toolbar_key(&self) -> String {
        format!("edit_tool/{}|{}", self.key, self.command_key)
    }
}
