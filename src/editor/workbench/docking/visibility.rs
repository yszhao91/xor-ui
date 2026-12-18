//! 原工作台visibility职责叶；不复制作者或布局。
use super::*;
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn show_panel(&mut self, panel_key: &str) -> bool {
        if (self.profile.sidebar_panel_keys.contains(&panel_key)
            || self.sidebar_tabs_keys.iter().any(|key| key == panel_key))
            && self.mode == WorkbenchMode::Main
        {
            return self.activate_sidebar_panel(panel_key);
        }
        self.show_panel_raw(panel_key)
    }
    pub(in crate::editor::workbench) fn show_panel_raw(&mut self, panel_key: &str) -> bool {
        if panel_key == "game" {
            return false;
        }
        let panel_key = self.canonical_view_key(panel_key);
        if self.sidebar_detached_keys.contains(panel_key) {
            return false;
        }
        self.ensure_panel_views(panel_key);
        if self.dock_layout.contains_tab_key(panel_key) {
            if let Some(id) = self.dock_layout.panel_for_tab(panel_key) {
                self.dock_layout.set_panel_visible(&id, true);
            }
            self.dock_layout.activate_tab_by_key(panel_key);
            return true;
        }
        if let Some(panel) =
            self.read_state(|state| state.registered_host_panels.get(panel_key).cloned())
        {
            let mut tab = DockPanelTab::new(&panel.descriptor.id, panel.descriptor.label);
            tab.icon = panel.icon.or_else(|| {
                Self::dock_panel_icon(&panel.descriptor.id).map(|icon| icon.key().into())
            });
            let region = self.default_region_for_new_view(panel_key);
            let changed = if panel.descriptor.category != "diagnostics"
                && self.dock_layout.contains_tab_key(&panel.target_panel_id)
            {
                self.dock_layout.attach_tab_relative_to_key(
                    tab,
                    &panel.target_panel_id,
                    panel.direction,
                )
            } else {
                self.attach_in_region(tab, region)
            };
            return changed;
        }
        let configured = match panel_key {
            "hierarchy" => self.profile.dock_labels.hierarchy,
            "scene" => self.profile.dock_labels.scene,
            "project" => self.profile.dock_labels.project,
            "console" => self.profile.dock_labels.console,
            "output_log" => self.profile.dock_labels.output_log,
            "inspector" => self.profile.dock_labels.inspector,
            "ai_assistant" => self.profile.dock_labels.ai,
            _ => "",
        };
        let label = if configured.is_empty() {
            match panel_key {
                "hierarchy" => t("editor.hierarchy"),
                "scene" => t("editor.scene"),
                "project" => t("editor.project"),
                "console" => t("editor.console"),
                "terminal" => t("terminal.title"),
                "output_log" => t("editor.output_log"),
                "inspector" => t("editor.inspector"),
                "tools" => t("workspace.tools"),
                "ai_assistant" => t("editor.ai_assistant"),
                _ => panel_key.to_string(),
            }
        } else {
            configured.to_string()
        };
        let label = label.to_string();
        self.reattach_panel(Self::dock_panel_tab(panel_key, &label, ""))
    }

    /// 切换工具面板可见性；移除最后一个页签时由 DockLayout 自动收拢空分区。
    pub(in crate::editor::workbench) fn toggle_panel(&mut self, panel_key: &str) -> bool {
        if !self.dock_layout.contains_tab_key(panel_key) {
            return self.show_panel(panel_key);
        }
        let changed = self.dock_layout.take_tab_by_key(panel_key).is_some();
        if changed {
            self.dock_layout.layout();
        }
        changed
    }
}
