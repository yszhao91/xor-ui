//! 浮窗归还以一次候选树预检全部来源对；失败不修改原main或消耗作者。
use super::*;
use crate::core::DockContainerMetadata;
use workspace::{containers::group_ids, view_regions::ViewRegion};
impl EditorWorkbench {
    pub fn reattach_panels_in_containers(
        &mut self,
        panels: Vec<(DockPanelTab, DockContainerMetadata)>,
    ) -> Result<bool, String> {
        if panels.is_empty() {
            return Ok(false);
        }
        let mut candidate = DockLayout::new(self.dock_bounds());
        candidate.root = self.dock_layout.root.clone();
        let mut keys = Vec::new();
        let mut shown = Vec::new();
        for (tab, container) in panels {
            container.validate().map_err(str::to_owned)?;
            let role = container.role.as_deref().ok_or("归还容器缺少明确role")?;
            if candidate.contains_tab_key(&tab.key) {
                return Err(format!("归还目标已有同名Tab：{}", tab.key));
            }
            let target = candidate
                .root
                .as_ref()
                .and_then(|root| group_ids(root, role).into_iter().next());
            let key = tab.key.clone();
            let changed = if let Some(target) = target {
                candidate.attach_tab_to_panel(tab, &target, crate::DockDirection::Center, None)
            } else {
                let direction = match ViewRegion::from_role(Some(role)) {
                    ViewRegion::PrimarySidebar => crate::DockDirection::Left,
                    ViewRegion::SecondarySidebar => crate::DockDirection::Right,
                    ViewRegion::Panel => crate::DockDirection::Bottom,
                    ViewRegion::Editor => {
                        if candidate.root.is_some() {
                            crate::DockDirection::Right
                        } else {
                            crate::DockDirection::Center
                        }
                    }
                    ViewRegion::Unassigned => return Err(format!("缺少可归还的原容器：{role}")),
                };
                candidate.attach_tab_at_edge(tab, direction, container)
            };
            if !changed {
                return Err(format!("原容器不能接纳Tab：{key}"));
            }
            if let Some(id) = candidate.panel_for_tab(&key) {
                shown.push(id);
            }
            keys.push(key);
        }
        if let Some(root) = candidate.root.as_ref() {
            Self::validate_dock_layouts([root])?;
        }
        self.dock_layout.cancel_active_drag();
        self.dock_layout.root = candidate.root;
        for key in keys {
            self.sidebar_detached_keys.remove(&key);
        }
        for id in shown {
            self.dock_layout.set_panel_visible(&id, true);
        }
        self.dock_layout.layout();
        Ok(true)
    }
}
