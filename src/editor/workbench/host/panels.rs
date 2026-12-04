//! 宿主自定义集合面板契约。
//!
//! xor-ui 只维护停靠、绘制和实体选择映射，不解释任何宿主领域标签。

use std::collections::HashSet;

use xor_ui::core::DockDirection;

use super::catalogs::EditorPanelDescriptor;
use crate::editor::workbench::EditorWorkbench;

/// 宿主集合面板中的一个可选择条目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorHostPanelItem {
    pub entity_id: String,
    pub label: String,
}

impl EditorHostPanelItem {
    pub fn new(entity_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            entity_id: entity_id.into(),
            label: label.into(),
        }
    }
}

/// 宿主权威的通用集合面板快照。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EditorHostPanelModel {
    pub panel_id: String,
    pub summary: String,
    pub items: Vec<EditorHostPanelItem>,
}

#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct RegisteredHostPanel {
    pub descriptor: EditorPanelDescriptor,
    pub target_panel_id: String,
    pub direction: DockDirection,
    pub open_by_default: bool,
    pub icon: Option<String>,
}

impl EditorWorkbench {
    /// 注册宿主面板及其默认停靠位置，不注册任何领域渲染逻辑。
    pub fn register_host_panel(
        &mut self,
        descriptor: EditorPanelDescriptor,
        target_panel_id: impl Into<String>,
        direction: DockDirection,
    ) -> bool {
        if !self.register_host_panel_deferred(descriptor.clone(), target_panel_id, direction) {
            return false;
        }
        self.with_state(|s| {
            s.registered_host_panels
                .get_mut(&descriptor.id)
                .unwrap()
                .open_by_default = true
        });
        self.show_panel_raw(&descriptor.id)
    }

    /// 只登记集合视图及默认位置，文件激活不能顺便打开或聚焦辅助视图。
    pub fn register_host_panel_deferred(
        &mut self,
        descriptor: EditorPanelDescriptor,
        target_panel_id: impl Into<String>,
        direction: DockDirection,
    ) -> bool {
        if descriptor.id.trim().is_empty() || descriptor.label.trim().is_empty() {
            return false;
        }
        let target_panel_id = target_panel_id.into();
        let panel_id = descriptor.id.clone();
        let icon = self.read_state(|s| {
            s.registered_host_panels
                .get(&panel_id)
                .and_then(|p| p.icon.clone())
        });
        self.with_state(|state| {
            state.registered_host_panels.insert(
                panel_id.clone(),
                RegisteredHostPanel {
                    descriptor,
                    target_panel_id: target_panel_id.clone(),
                    direction,
                    open_by_default: false,
                    icon,
                },
            );
            state.host_panel_catalog_revision = state.host_panel_catalog_revision.wrapping_add(1);
        });
        true
    }

    /// 领域所有者为自己的面板提供经审核的语义图标；UI不猜测领域名称。
    pub fn set_host_panel_icon(&mut self, id: &str, icon: crate::SemanticIcon) {
        let changed = self.with_state(|s| {
            if let Some(panel) = s.registered_host_panels.get_mut(id) {
                if panel.icon.as_deref() == Some(icon.key()) {
                    return false;
                }
                panel.icon = Some(icon.key().into());
                s.host_panel_catalog_revision = s.host_panel_catalog_revision.wrapping_add(1);
                return true;
            }
            false
        });
        if changed {
            self.sidebar_tabs_keys.clear();
        }
        fn update(node: &mut xor_ui::DockNode, id: &str, icon: &str) {
            match node {
                xor_ui::DockNode::Panel { tabs, .. } => {
                    if let Some(tab) = tabs.iter_mut().find(|tab| tab.key == id) {
                        tab.icon = Some(icon.into());
                    }
                }
                xor_ui::DockNode::Split { first, second, .. } => {
                    update(first, id, icon);
                    update(second, id, icon);
                }
            }
        }
        if let Some(root) = self.dock_layout.root.as_mut() {
            update(root, id, icon.key());
        }
    }

    /// 原子替换宿主面板数据；条目必须映射到当前场景中的真实实体。
    pub fn set_host_panel_model(&self, model: EditorHostPanelModel) -> bool {
        self.with_state(|state| {
            if !state.registered_host_panels.contains_key(&model.panel_id)
                || state.registered_tool_panels.contains(&model.panel_id)
            {
                return false;
            }
            let mut ids = HashSet::new();
            if model.items.iter().any(|item| {
                item.entity_id.trim().is_empty()
                    || !ids.insert(item.entity_id.as_str())
                    || !state
                        .entities
                        .iter()
                        .any(|entity| entity.id == item.entity_id)
            }) {
                return false;
            }
            if state.host_panel_models.get(&model.panel_id) == Some(&model) {
                return false;
            }
            state
                .host_panel_models
                .insert(model.panel_id.clone(), model);
            true
        })
    }

    pub(in crate::editor::workbench) fn is_host_panel(&self, panel_id: &str) -> bool {
        self.read_state(|state| {
            state.registered_host_panels.contains_key(panel_id)
                && !state.registered_tool_panels.contains(panel_id)
        })
    }
}
