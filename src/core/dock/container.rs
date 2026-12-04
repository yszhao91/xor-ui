//! 中立容器数据只属于原Dock叶；宿主解释角色，不从内容key决定布局。
use super::{Arc, DockDirection, DockLayout, DockNode, PanelTab};
use serde::{Deserialize, Serialize};

/// 原容器为空时的拓扑/几何行为；默认保持通用Dock移除空组的语义。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DockEmptyBehavior {
    #[default]
    Remove,
    KeepHidden,
    KeepVisible,
}

/// 可序列化的宿主中立资格；不复制作者、焦点、选区或位置旁表。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DockContainerMetadata {
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub empty: DockEmptyBehavior,
}

impl DockContainerMetadata {
    /// 只验证有界命名格式；未知插件role仍可往返，不解析业务命名空间。
    pub fn validate(&self) -> Result<(), &'static str> {
        let Some(role) = self.role.as_deref() else {
            return Ok(());
        };
        if role.is_empty()
            || role.len() > 128
            || !role.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-' | b':' | b'/')
            })
        {
            return Err("Dock容器role格式无效");
        }
        Ok(())
    }

    /// 新分割继承目的角色；保留最后空槽的资格不复制到每个临时分组。
    pub(super) fn for_split(&self) -> Self {
        Self {
            role: self.role.clone(),
            empty: DockEmptyBehavior::Remove,
        }
    }
}

/// 原叶的借用投影；字段引用原数据，不能成为第二份区域缓存。
#[derive(Clone, Copy)]
pub struct DockPanelRef<'a> {
    pub id: &'a str,
    pub container: &'a DockContainerMetadata,
    pub tabs: &'a [PanelTab],
    pub active_tab: usize,
}

impl DockPanelRef<'_> {
    /// 空的隐藏保留组不占几何；空编辑区可作为真实Drop表面。
    pub fn has_geometry(&self) -> bool {
        !self.tabs.is_empty() || self.container.empty == DockEmptyBehavior::KeepVisible
    }
}

/// 根边缘由宿主指向原容器，或明确创建新容器；不按内容key猜位置。
#[derive(Clone, Debug)]
pub enum DockContainerIntent {
    Existing(String),
    Create(DockContainerMetadata),
}
pub(super) type DockNewContainerPolicy =
    Arc<dyn Fn(Option<&DockNode>, DockDirection) -> Option<DockContainerIntent> + Send + Sync>;

impl DockNode {
    /// 直接读取原Panel，包括合法空组；Split没有Panel资格。
    pub fn panel_ref(&self) -> Option<DockPanelRef<'_>> {
        match self {
            Self::Panel {
                id,
                tabs,
                active_tab,
                container,
            } => Some(DockPanelRef {
                id,
                tabs,
                active_tab: *active_tab,
                container,
            }),
            Self::Split { .. } => None,
        }
    }
}

impl DockLayout {
    /// 借原树定位真实容器，合法空组也可返回；不查首个内容key。
    pub fn panel(&self, id: &str) -> Option<DockPanelRef<'_>> {
        self.root.as_ref()?.find_node(id)?.panel_ref()
    }
    /// 根边缘/空树的新容器意图归宿主；拒绝返回None，通用Dock默认中立。
    pub fn with_new_container_policy(
        mut self,
        policy: impl Fn(Option<&DockNode>, DockDirection) -> Option<DockContainerIntent>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.new_container_policy = Some(Arc::new(policy));
        self
    }
    pub(super) fn new_container_intent(
        &self,
        direction: DockDirection,
    ) -> Option<DockContainerIntent> {
        let intent = match &self.new_container_policy {
            Some(policy) => policy(self.root.as_ref(), direction),
            None => Some(DockContainerIntent::Create(DockContainerMetadata::default())),
        }?;
        match &intent {
            DockContainerIntent::Create(metadata) if metadata.validate().is_err() => None,
            DockContainerIntent::Existing(id) if self.panel(id).is_none() => None,
            _ => Some(intent),
        }
    }
    /// 按目的容器插入原Tab；Center不接受来源覆盖，显式metadata仅供新分割。
    pub fn attach_tab_to_panel(
        &mut self,
        tab: PanelTab,
        target: &str,
        direction: DockDirection,
        new_container: Option<DockContainerMetadata>,
    ) -> bool {
        if self.contains_tab_key(&tab.key) {
            self.activate_tab_by_key(&tab.key);
            return true;
        }
        if self.panel(target).is_none()
            || new_container
                .as_ref()
                .is_some_and(|value| value.validate().is_err())
        {
            return false;
        }
        let direction = self.insertion_direction(target, direction);
        let Some(mut root) = self.root.clone() else {
            return false;
        };
        let changed = Self::split_panel_with_tab(&mut root, target, direction, tab, new_container);
        if changed {
            self.root = Some(root);
            self.hidden_panels.remove(target);
            if self
                .maximized_panel
                .as_deref()
                .is_some_and(|id| id != target)
            {
                self.maximized_panel = None;
            }
            self.compute_layout();
        }
        changed
    }
    /// 明确宿主资格的根边缘装配；只有成功插入才提交原树。
    pub fn attach_tab_at_edge(
        &mut self,
        tab: PanelTab,
        direction: DockDirection,
        container: DockContainerMetadata,
    ) -> bool {
        if self.contains_tab_key(&tab.key)
            || container.validate().is_err()
            || (direction == DockDirection::Center && self.root.is_some())
        {
            return false;
        }
        self.root = Some(Self::wrap_root_with_tab_at_edge(
            self.root.take(),
            direction,
            tab,
            container,
        ));
        self.compute_layout();
        true
    }
}
