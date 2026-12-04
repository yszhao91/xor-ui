//! 宿主菜单状态投影；不保存业务对象、历史或执行第二套命令。
use super::super::EditorWorkbench;

/// 原命令的显示资格，领域宿主从当前数据推导；菜单与工具带共享。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorMenuItemState {
    pub command: String,
    pub disabled: bool,
    pub checked: bool,
}

impl EditorWorkbench {
    /// 当前文档仅发布领域资格；不会覆盖文件/项目/终端的宿主状态。
    pub fn set_document_menu_item_states(&self, items: Vec<EditorMenuItemState>) -> bool {
        self.with_state(|state| {
            if state.document_menu_states == items {
                return false;
            }
            state.document_menu_states = items;
            state.host_menu_revision = state.host_menu_revision.wrapping_add(1);
            true
        })
    }
    /// 相同状态不重建菜单；最近文档工厂重建时继续应用同一宿主投影。
    pub fn set_menu_item_states(&self, items: Vec<EditorMenuItemState>) -> bool {
        self.with_state(|state| {
            if state.host_menu_states == items {
                return false;
            }
            state.host_menu_states = items;
            state.host_menu_revision = state.host_menu_revision.wrapping_add(1);
            true
        })
    }
}

impl super::super::state::EditorWorkbenchState {
    pub(in crate::editor::workbench) fn menu_item_states(
        &self,
    ) -> impl Iterator<Item = &EditorMenuItemState> {
        self.document_menu_states
            .iter()
            .chain(self.host_menu_states.iter().filter(|item| {
                !self
                    .document_menu_states
                    .iter()
                    .any(|domain| domain.command == item.command)
            }))
    }
}
