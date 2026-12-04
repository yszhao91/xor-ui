//! 工具面板与工作台的最小 retained-mode 装配。

use xor_ui::core::DockDirection;

use super::{EditorToolPanelModel, EditorToolPanelRequest};
use crate::editor::workbench::{EditorPanelDescriptor, EditorWorkbench};

#[cfg(test)]
mod draft_tests;
#[cfg(test)]
mod tests;

impl EditorWorkbench {
    /// 注册独立工具面板及默认停靠位置，不复用场景实体集合注册表。
    pub fn register_tool_panel(
        &mut self,
        descriptor: EditorPanelDescriptor,
        target_panel_id: impl Into<String>,
        direction: DockDirection,
    ) -> bool {
        if !self.register_tool_panel_deferred(descriptor.clone(), target_panel_id, direction) {
            return false;
        }
        self.with_state(|state| {
            state
                .registered_host_panels
                .get_mut(&descriptor.id)
                .unwrap()
                .open_by_default = true;
        });
        self.show_panel_raw(&descriptor.id)
    }

    /// 注册可由菜单/命令面板打开的工具面板，保留默认位置且不抢占初始工作区。
    pub fn register_tool_panel_deferred(
        &mut self,
        descriptor: EditorPanelDescriptor,
        target_panel_id: impl Into<String>,
        direction: DockDirection,
    ) -> bool {
        if descriptor.id.trim().is_empty() || descriptor.label.trim().is_empty() {
            return false;
        }
        let panel_id = descriptor.id.clone();
        let target_panel_id = target_panel_id.into();
        self.with_state(|state| {
            state.registered_tool_panels.insert(panel_id.clone());
            state.registered_host_panels.insert(
                panel_id,
                super::super::panels::RegisteredHostPanel {
                    descriptor,
                    target_panel_id,
                    direction,
                    open_by_default: false,
                    icon: None,
                },
            );
            state.host_panel_catalog_revision = state.host_panel_catalog_revision.wrapping_add(1);
        });
        true
    }

    /// 发布宿主权威模型。相同 revision 会保留正在编辑的本地草稿。
    pub fn set_tool_panel_model(&self, model: EditorToolPanelModel) -> bool {
        self.publish_tool_panel_model(model, false)
    }
    /// 连续事实刷新可保留同ID字段的草稿、焦点及IME；文档切换仍走默认重置策略。
    pub fn set_tool_panel_model_preserving_drafts(&self, model: EditorToolPanelModel) -> bool {
        self.publish_tool_panel_model(model, true)
    }
    fn publish_tool_panel_model(&self, model: EditorToolPanelModel, preserve: bool) -> bool {
        if model.validate().is_err() {
            return false;
        }
        self.with_state(|state| {
            let panel_id = model.panel_id.to_string();
            if !state.registered_tool_panels.contains(&panel_id) {
                return false;
            }
            match state.tool_panel_sessions.get_mut(&panel_id) {
                Some(session) if session.model == model => false,
                Some(session) => {
                    if preserve {
                        session.model.revision = model.revision;
                    }
                    session.reconcile(model);
                    true
                }
                None => {
                    state.tool_panel_sessions.insert(
                        panel_id,
                        crate::editor::workbench::state::tool_panel::EditorToolPanelSession::new(
                            model,
                        ),
                    );
                    true
                }
            }
        })
    }

    /// 一次性取出按发生顺序排列的工具面板请求。
    pub fn take_tool_panel_requests(&self) -> Vec<EditorToolPanelRequest> {
        self.with_state(|state| std::mem::take(&mut state.tool_panel_requests))
    }

    /// 按面板贡献者消费，其他插件的事件保留原顺序。
    pub fn take_tool_panel_requests_for(&self, ids: &[&str]) -> Vec<EditorToolPanelRequest> {
        self.with_state(|state| {
            let mut accepted = Vec::new();
            let mut retained = Vec::new();
            for request in std::mem::take(&mut state.tool_panel_requests) {
                let id = match &request {
                    EditorToolPanelRequest::Action(r) => r.panel_id.as_str(),
                    EditorToolPanelRequest::ValueChanged(r) => r.panel_id.as_str(),
                    EditorToolPanelRequest::TableSelectionChanged(r) => r.panel_id.as_str(),
                };
                if ids.contains(&id) {
                    accepted.push(request)
                } else {
                    retained.push(request)
                }
            }
            state.tool_panel_requests = retained;
            accepted
        })
    }

    pub(in crate::editor::workbench) fn is_tool_panel(&self, panel_id: &str) -> bool {
        self.read_state(|state| state.registered_tool_panels.contains(panel_id))
    }
}
