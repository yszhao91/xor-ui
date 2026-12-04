//! 原工作台reset职责叶；不复制作者或布局。
use super::*;
impl EditorWorkbench {
    pub fn take_dock_layout_reset_requested(&mut self) -> bool {
        std::mem::take(&mut self.layout_reset_requested)
    }
    pub(in crate::editor::workbench) fn request_reset_dock_layout(&mut self) {
        self.reset_dock_layout();
        self.layout_reset_requested = true;
    }

    pub(in crate::editor::workbench) fn reset_dock_layout(&mut self) {
        // 重置只还原容器布局；原活动文件与Tab实例继续归原作者。
        let active_editor = self
            .dock_layout
            .get_active_tab_rects()
            .into_iter()
            .find(|(key, _)| self.view_region(key) == workspace::view_regions::ViewRegion::Editor)
            .map(|(key, _)| if key == "game" { "scene".into() } else { key })
            .unwrap_or_else(|| "scene".into());
        let documents = self
            .dock_layout
            .all_tabs()
            .into_iter()
            .filter(|tab| {
                // 延迟面板保持原模型，但不因曾经打开而升级为默认常驻页。
                !self.read_state(|state| {
                    state
                        .registered_host_panels
                        .get(&tab.key)
                        .is_some_and(|panel| !panel.open_by_default)
                })
            })
            .collect::<Vec<_>>();
        self.dock_layout.show_all_panels();
        let host_panels = self.read_state(|state| {
            state
                .registered_host_panels
                .values()
                .filter(|panel| panel.open_by_default)
                .cloned()
                .collect::<Vec<_>>()
        });
        self.dock_layout.root = Some(Self::build_dock_root_for_domain(
            self.dock_bounds().width,
            self.size.1,
            self.profile.layout,
            self.profile.dock_labels,
        ));
        self.normalize_terminal_views();
        for key in &self.sidebar_detached_keys {
            self.dock_layout.take_tab_by_key(key);
        }
        for panel in host_panels {
            let tab =
                DockPanelTab::new(panel.descriptor.id.clone(), panel.descriptor.label.clone());
            let region = self.default_region_for_new_view(&tab.key);
            self.attach_in_region(tab, region);
        }
        if let Some(root) = self.dock_layout.root.as_mut() {
            workspace::restore_tabs(root, &documents);
        }
        for tab in documents {
            if self.dock_layout.contains_tab_key(&tab.key)
                || self.sidebar_detached_keys.contains(&tab.key)
            {
                continue;
            }
            let region = self.default_region_for_new_view(&tab.key);
            self.attach_in_region(tab, region);
        }
        if self.game_view_enabled {
            self.enable_game_view();
        }
        self.dock_layout.activate_tab_by_key(&active_editor);
        self.dock_layout.layout();
    }
}
