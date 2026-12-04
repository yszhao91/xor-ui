//! 工作台停靠、菜单和状态区几何，保持布局计算独立于面板生命周期。
use super::*;
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dock_bounds(&self) -> Rect {
        match self.mode {
            WorkbenchMode::Main => {
                let mut bounds =
                    layout::dock_bounds_for_profile(self.size.0, self.size.1, &self.profile);
                let height = self.workspace_tab_height();
                bounds.y += height;
                bounds.height = (bounds.height - height).max(0.0);
                bounds
            }
            WorkbenchMode::Detached => Rect::new(0.0, 0.0, self.size.0, self.size.1),
        }
    }

    #[cfg(test)]
    pub(in crate::editor::workbench) fn dock_bounds_for_size(width: f32, height: f32) -> Rect {
        layout::dock_bounds_for_size(width, height)
    }

    pub(in crate::editor::workbench) fn menu_bar_rect(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, layout::menu_height(&self.profile))
    }

    /// 壳层工具区的原几何合同；Sidebar/Workspace Tab不得跟随文档工具带搬迁。
    pub(in crate::editor::workbench) fn toolbar_rect(&self) -> Rect {
        layout::toolbar_rect(self.size, &self.profile)
    }

    /// 同一原Toolbar的当前呈现位置；仅其模型与事件路由消费文档投影。
    pub(in crate::editor::workbench) fn presented_toolbar_rect(&self) -> Rect {
        self.document_toolbar_rect()
            .unwrap_or_else(|| self.toolbar_rect())
    }

    pub(in crate::editor::workbench) fn status_bar_rect(&self) -> Rect {
        let height = layout::status_height(&self.profile);
        Rect::new(0.0, self.size.1 - height, self.size.0, height)
    }

    pub(in crate::editor::workbench) fn dock_content_rect(panel_rect: Rect) -> Rect {
        layout::dock_content_rect(panel_rect)
    }
}
