//! 顶层项目页签仅呈现会话身份，切换与关闭由宿主执行。
use super::*;
mod events;
mod rendering;

/// 一个真实项目/独立文件会话的 UI 投影，不持有作者数据。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorWorkspaceSessionTab {
    pub id: String,
    pub title: String,
    pub modified: bool,
}

#[derive(Default)]
pub(super) struct WorkspaceTabs {
    tabs: Vec<EditorWorkspaceSessionTab>,
    active: String,
    offset: usize,
    hovered: Option<String>,
}

const HEIGHT: f32 = 32.0;
const WIDTH: f32 = 160.0;

impl EditorWorkbench {
    /// 单页签折叠后，命令中心仍显示活动项目身份，不能只显示同名关卡。
    pub(in crate::editor::workbench) fn workspace_caption(&self) -> String {
        self.workspace_tabs
            .tabs
            .iter()
            .find(|tab| tab.id == self.workspace_tabs.active)
            .map_or_else(
                || self.read_state(|state| state.scene_name.clone()),
                |tab| tab.title.clone(),
            )
    }
    /// 窗口的空占位页只有没有用户输入时才能被首个项目替换。
    pub fn has_workspace_activity(&self) -> bool {
        self.read_state(|state| {
            !state.console.history().is_empty()
                || state
                    .console
                    .entries()
                    .iter()
                    .any(|entry| entry.kind == EditorConsoleEntryKind::Command)
                || !state.console_input.value().trim().is_empty()
                || !state.ai_input.value().trim().is_empty()
                || state
                    .ai_model
                    .messages
                    .iter()
                    .any(|message| message.role == EditorAiRole::User)
        })
    }
    /// 发布当前窗口的真实会话列表；单工作区折叠顶层 Tab 行。
    pub fn set_workspace_sessions(
        &mut self,
        tabs: Vec<EditorWorkspaceSessionTab>,
        active: String,
    ) -> bool {
        let scope =
            (!active.is_empty() && tabs.iter().any(|tab| tab.id == active)).then(|| active.clone());
        let scope_changed = self.with_state(|state| {
            let changed = state.workspace_session_id != scope;
            state.workspace_session_id = scope;
            changed
        });
        if self.workspace_tabs.tabs == tabs && self.workspace_tabs.active == active {
            return scope_changed;
        }
        self.workspace_tabs.tabs = tabs;
        self.workspace_tabs.active = active;
        let capacity = self.workspace_tab_capacity();
        if let Some(index) = self
            .workspace_tabs
            .tabs
            .iter()
            .position(|tab| tab.id == self.workspace_tabs.active)
        {
            if index < self.workspace_tabs.offset {
                self.workspace_tabs.offset = index;
            }
            if index >= self.workspace_tabs.offset + capacity {
                self.workspace_tabs.offset = index + 1 - capacity;
            }
        }
        self.dock_layout.set_bounds(self.dock_bounds());
        self.dock_layout.layout();
        true
    }

    pub(super) fn workspace_tab_height(&self) -> f32 {
        if self.mode == WorkbenchMode::Main && self.workspace_tabs.tabs.len() > 1 {
            HEIGHT
        } else {
            0.0
        }
    }

    fn workspace_tab_rect(&self) -> Rect {
        Rect::new(
            0.0,
            self.toolbar_rect().bottom(),
            self.size.0,
            self.workspace_tab_height(),
        )
    }

    fn workspace_tab_capacity(&self) -> usize {
        ((self.size.0 - layout::sidebar_width(self.size.0, &self.profile) - 56.0) / WIDTH)
            .floor()
            .max(1.0) as usize
    }

    fn workspace_tab_bounds(&self, visible: usize) -> Rect {
        let rect = self.workspace_tab_rect();
        Rect::new(
            layout::sidebar_width(self.size.0, &self.profile) + visible as f32 * WIDTH,
            rect.y,
            WIDTH,
            rect.height,
        )
    }
}

#[cfg(test)]
mod tests;
