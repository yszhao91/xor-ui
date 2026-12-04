//! Activity Bar投影原主侧栏和显式常驻入口；显示入口不改变原容器。
use super::*;
use crate::editor::workbench::workspace::view_regions::ViewRegion;
impl EditorWorkbench {
    pub(super) fn sidebar_panel_tabs(&self) -> Vec<DockPanelTab> {
        let mut tabs = Vec::new();
        let all = self.all_panels();
        for key in self.profile.sidebar_panel_keys {
            let tab = all
                .iter()
                .find(|tab| tab.key == *key)
                .cloned()
                .unwrap_or_else(|| {
                    let label = t(match *key {
                        "explorer" => "editor.project.explorer",
                        "source_control" => "editor.scm.title",
                        "hierarchy" => "sidebar.hierarchy",
                        "tools" => "workspace.tools",
                        "project" => "sidebar.project",
                        "ai_assistant" => "sidebar.ai",
                        "console" => "editor.console",
                        "output_log" => "sidebar.logs",
                        _ => key,
                    });
                    Self::dock_panel_tab(key, &label, "")
                });
            if !self.profile.compact_shell
                || !self.dock_layout.contains_tab_key(key)
                || self.view_region(key) == ViewRegion::PrimarySidebar
                || *key == "ai_assistant"
            {
                tabs.push(tab);
            }
        }
        for tab in all {
            if self.view_region(&tab.key) == ViewRegion::PrimarySidebar
                && !tabs.iter().any(|item| item.key == tab.key)
            {
                tabs.push(tab);
            }
        }
        tabs
    }
}
