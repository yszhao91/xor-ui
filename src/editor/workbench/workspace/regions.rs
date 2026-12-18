//! 区域命令读原Panel role；新视图默认目的不能代替现有位置资格。
use super::view_regions::ViewRegion;
use super::*;
impl EditorWorkbench {
    fn diagnostic_group_id(&self) -> Option<String> {
        self.dock_layout.root.as_ref().and_then(|root| {
            super::containers::group_ids(root, ViewRegion::Panel.role())
                .into_iter()
                .next()
        })
    }
    pub(in crate::editor::workbench) fn apply_region_command(
        &mut self,
        ctx: &mut crate::EventCtx,
        key: &str,
    ) -> bool {
        let sidebar = match key {
            "window/toggle_primary_sidebar" => Some(ViewRegion::PrimarySidebar),
            "window/toggle_secondary_sidebar" => Some(ViewRegion::SecondarySidebar),
            _ => None,
        };
        if let Some(region) = sidebar {
            let groups = self
                .dock_layout
                .root
                .as_ref()
                .map(|root| super::containers::group_ids(root, region.role()))
                .unwrap_or_default();
            if groups.is_empty() {
                let key = if region == ViewRegion::PrimarySidebar {
                    if self.read_state(|s| s.project_browser.enabled) {
                        "explorer"
                    } else {
                        "hierarchy"
                    }
                } else {
                    "inspector"
                };
                self.show_panel_raw(key);
            } else {
                let visible = groups
                    .iter()
                    .any(|id| self.dock_layout.is_panel_visible(id));
                for id in groups {
                    if id == "project-object-tree"
                        && self.read_state(|s| s.project_browser.hierarchy_parked)
                    {
                        if visible {
                            self.with_state(|s| s.project_browser.hierarchy_parked = false);
                        }
                        continue;
                    }
                    self.dock_layout.set_panel_visible(&id, !visible);
                }
            }
            return true;
        }
        match key {
            "window/maximize_panel" => {
                if self.dock_layout.maximized_panel().is_some() {
                    self.dock_layout.set_maximized_panel(None);
                } else if let Some(id) = self.diagnostic_group_id() {
                    self.dock_layout.set_maximized_panel(Some(&id));
                }
            }
            "window/toggle_panel" => {
                if let Some(id) = self.diagnostic_group_id() {
                    let visible = self.dock_layout.is_panel_visible(&id);
                    self.dock_layout.set_panel_visible(&id, !visible);
                } else {
                    self.show_panel_raw("console");
                }
            }
            "window/focus_explorer" => {
                if self.read_state(|s| s.project_browser.enabled) {
                    self.show_panel_raw("explorer");
                    self.with_state(|s| s.project_browser.focus = Some("explorer".into()));
                    ctx.request_focus(self.component_id);
                } else {
                    self.show_panel_raw("hierarchy");
                    ctx.request_focus(self.read_state(|s| s.hierarchy_search.id()));
                }
            }
            "window/focus_console" => {
                if self.profile.terminal_enabled {
                    self.open_terminal(ctx);
                } else {
                    self.show_panel_raw("console");
                    ctx.request_focus(self.read_state(|s| s.console_input.id()));
                }
            }
            "window/focus_output" => {
                self.show_panel_raw("output_log");
                ctx.request_focus(self.read_state(|s| s.output_log_search.id()));
            }
            _ => return false,
        }
        true
    }
    /// 原隐藏组序列化投影，包括被显式隐藏的合法空组。
    pub fn hidden_dock_panels(&self) -> Vec<String> {
        let mut ids = self.dock_layout.hidden_panel_ids();
        if self.read_state(|s| s.project_browser.hierarchy_parked) {
            ids.retain(|id| id != "project-object-tree");
        }
        ids
    }
    pub fn maximized_dock_panel(&self) -> Option<String> {
        self.dock_layout.maximized_panel().map(str::to_owned)
    }
    pub fn restore_maximized_dock_panel(&mut self, id: Option<&str>) {
        self.dock_layout.set_maximized_panel(id);
    }
    pub fn restore_hidden_dock_panels(&mut self, ids: &[String]) {
        self.with_state(|s| s.project_browser.hierarchy_parked = false);
        self.dock_layout.show_all_panels();
        for id in ids {
            self.dock_layout.set_panel_visible(id, false);
        }
    }
}
