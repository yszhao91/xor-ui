//! 工具条目与外观配置；默认有框外观保持已有调用合同。
use super::groups::ToolbarGroupPresentation;
use crate::core::SemanticIcon;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarItemKind {
    Button,
    Toggle,
    Dropdown,
    GroupLabel,
    Separator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarItemPlacement {
    Start,
    End,
    /// Ribbon 上方的上下文路径；其他外观按普通起始条目布局。
    ContextStart,
    /// Ribbon 上方右侧的结束/返回操作，沿用原工具栏事件所有者。
    ContextEnd,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolbarItem {
    pub key: String,
    pub label: String,
    pub tooltip: Option<String>,
    pub icon: Option<SemanticIcon>,
    /// 已注册完整资源键；沿Tree同型贡献，不保存SVG正文或第二张资源目录。
    /// `Arc<String>`以瘦指针共享键缓冲，克隆条目不复制字符串。
    pub named_icon: Option<std::sync::Arc<String>>,
    pub kind: ToolbarItemKind,
    pub width: f32,
    pub disabled: bool,
    pub active: bool,
    /// 主要提交动作的主题强调；不改变普通按钮语义或选中状态。
    pub primary: bool,
    pub placement: ToolbarItemPlacement,
    /// 仅GroupLabel使用；所有成员从组头派生风格。
    pub group_presentation: Option<ToolbarGroupPresentation>,
}

impl ToolbarItem {
    pub fn button(key: impl Into<String>, label: impl Into<String>, width: f32) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            tooltip: None,
            icon: None,
            named_icon: None,
            kind: ToolbarItemKind::Button,
            width,
            disabled: false,
            active: false,
            primary: false,
            placement: ToolbarItemPlacement::Start,
            group_presentation: None,
        }
    }

    pub fn icon_button(key: impl Into<String>, icon: SemanticIcon, width: f32) -> Self {
        Self::button(key, "", width).icon(icon)
    }

    pub fn toggle(key: impl Into<String>, label: impl Into<String>, width: f32) -> Self {
        Self {
            kind: ToolbarItemKind::Toggle,
            ..Self::button(key, label, width)
        }
    }

    pub fn dropdown(key: impl Into<String>, label: impl Into<String>, width: f32) -> Self {
        Self {
            kind: ToolbarItemKind::Dropdown,
            ..Self::button(key, label, width)
        }
    }

    /// 创建不参与交互的工具分组标题。
    pub fn group_label(label: impl Into<String>, width: f32) -> Self {
        Self {
            key: String::new(),
            label: label.into(),
            tooltip: None,
            icon: None,
            named_icon: None,
            kind: ToolbarItemKind::GroupLabel,
            width,
            disabled: true,
            active: false,
            primary: false,
            placement: ToolbarItemPlacement::Start,
            group_presentation: None,
        }
    }

    /// 原工具组标记，ID用于设置/插件身份，标题仍可本地化。
    pub fn group(
        id: impl Into<String>,
        label: impl Into<String>,
        style: super::groups::ToolbarGroupStyle,
    ) -> Self {
        let id = id.into();
        let mut item = Self::group_label(label, 40.0);
        item.key = format!("toolbar/group/{id}");
        item.group_presentation = Some(ToolbarGroupPresentation { id, style });
        item
    }

    pub fn separator() -> Self {
        Self {
            key: String::new(),
            label: String::new(),
            tooltip: None,
            icon: None,
            named_icon: None,
            kind: ToolbarItemKind::Separator,
            width: 1.0,
            disabled: true,
            active: false,
            primary: false,
            placement: ToolbarItemPlacement::Start,
            group_presentation: None,
        }
    }

    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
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

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// 在同一原工具栏中强调提交按钮，仍共用原按压和键盘所有者。
    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }

    pub fn placement(mut self, placement: ToolbarItemPlacement) -> Self {
        self.placement = placement;
        self
    }
}

#[derive(Debug, Clone)]
pub struct ToolbarConfig {
    pub height: f32,
    pub padding_x: f32,
    pub gap: f32,
    pub button_height: f32,
    pub show_surface: bool,
    /// 工具型界面可使用克制外观，减少每个按钮的边框噪声。
    pub appearance: ToolbarAppearance,
    /// 所有条目的语义图标使用同一逻辑尺寸。
    pub icon_size: f32,
    /// 显式启用原Runtime中的单工具栏键盘焦点；默认保留已有宿主行为。
    pub keyboard_navigation: bool,
    /// 独立工具栏/Shelf自绘原Tooltip；旧工作台仍由原宿主显示提示。
    pub show_tooltips: bool,
}

/// 有框按钮适合独立操作区；安静外观适合编辑器连续工具区。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToolbarAppearance {
    #[default]
    Outlined,
    Quiet,
    /// 单一主动作沿同一Toolbar交互绘制实心主题色，不伪装成选中Toggle。
    Primary,
    /// 分组标题置于工具下方，不占用额外水平按钮槽；命中仍由原工具栏负责。
    Grouped,
    /// 上下文行与工具族分层；工具采用图标上置、短标题下置的呈现。
    Ribbon,
    /// 固定宽度的侧边工具带，沿用相同的动作与指针状态。
    Vertical,
    /// 竖向功能页导航，图标上置、短标题下置；选中态由宿主当前面板投影。
    NavigationRail,
    /// 单一工具正文按组折行，供Sidebar/底部工具页复用。
    GroupFlow,
}

impl ToolbarAppearance {
    pub(super) fn has_groups(self) -> bool {
        matches!(self, Self::Grouped | Self::Ribbon | Self::GroupFlow)
    }
}

impl ToolbarItemPlacement {
    pub(super) fn is_context(self) -> bool {
        matches!(self, Self::ContextStart | Self::ContextEnd)
    }

    pub(super) fn is_end(self) -> bool {
        matches!(self, Self::End | Self::ContextEnd)
    }
}

impl Default for ToolbarConfig {
    fn default() -> Self {
        Self {
            height: 44.0,
            padding_x: 12.0,
            gap: 8.0,
            button_height: 30.0,
            show_surface: true,
            appearance: ToolbarAppearance::Outlined,
            icon_size: 14.0,
            keyboard_navigation: false,
            show_tooltips: false,
        }
    }
}
