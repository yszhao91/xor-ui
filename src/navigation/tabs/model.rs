//! 标签内容与事件的公开类型，保持原序列化兼容。
use super::*;

/// 克隆为新控件，保留标签业务键与样式，丢弃捕获、通知和焦点身份。
impl Clone for Tabs {
    fn clone(&self) -> Self {
        let mut copy =
            Self::new(self.config.clone(), self.tabs.clone()).with_theme(self.theme.clone());
        copy.config.active_key.clone_from(&self.config.active_key);
        copy.layout_props = self.layout_props.clone();
        copy.transform = self.transform.clone();
        copy.size = self.size;
        copy.scroll_offset = self.scroll_offset;
        copy.reveal_active = self.reveal_active;
        copy
    }
}

/// Tab 事件
#[derive(Debug, Clone)]
pub enum TabEvent {
    /// Tab 被点击
    Click(String),
    /// Tab 编辑事件（添加或删除）
    Edit(String, EditAction),
    /// Tab 滚动事件
    Scroll(TabScrollDirection),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tab {
    /// 运行时UI实例资格；不参与序列化内容相等，也不代表领域作者代次。
    #[serde(skip, default = "uuid::Uuid::new_v4")]
    instance_id: crate::core::ComponentId,
    /// Tab 的唯一标识
    pub key: String,
    /// Tab 标签文本
    pub label: String,
    /// Tab 图标
    pub icon: Option<String>,
    /// 是否禁用
    pub disabled: bool,
    /// 是否可关闭（editable-card 模式）
    pub closable: bool,
    /// 自定义关闭图标
    pub close_icon: Option<String>,
    /// 被隐藏时是否渲染 DOM 结构
    pub force_render: bool,
    /// 被隐藏时是否销毁 DOM 结构
    pub destroy_on_hidden: bool,
}

impl Tab {
    /// Clone/标题同步保留资格，新建或反序列化实例生成新资格。
    pub fn instance_id(&self) -> crate::core::ComponentId {
        self.instance_id
    }

    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            instance_id: uuid::Uuid::new_v4(),
            key: key.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            closable: true,
            close_icon: None,
            force_render: false,
            destroy_on_hidden: false,
        }
    }

    /// 创建带图标的 Tab
    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 设置是否禁用
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 设置是否可关闭
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// 设置自定义关闭图标
    pub fn close_icon(mut self, icon: impl Into<String>) -> Self {
        self.close_icon = Some(icon.into());
        self
    }

    /// 设置强制渲染
    pub fn force_render(mut self, force_render: bool) -> Self {
        self.force_render = force_render;
        self
    }

    /// 设置销毁隐藏内容
    pub fn destroy_on_hidden(mut self, destroy: bool) -> Self {
        self.destroy_on_hidden = destroy;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabPlacement {
    Top,
    Bottom,
    Start,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabType {
    Line,
    Card,
    EditableCard,
}

/// 更多菜单配置
#[derive(Debug, Clone)]
pub struct MoreProps {
    /// 自定义折叠图标
    pub icon: Option<String>,
    /// 触发方式
    pub trigger: MoreTrigger,
}

impl Default for MoreProps {
    fn default() -> Self {
        Self {
            icon: None,
            trigger: MoreTrigger::Hover,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MoreTrigger {
    Hover,
    Click,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EditAction {
    Add,
    Remove,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabScrollDirection {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Debug, Clone)]
pub struct TabBarStyle {
    pub background: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabAnimation {
    Slide,
    Fade,
}
