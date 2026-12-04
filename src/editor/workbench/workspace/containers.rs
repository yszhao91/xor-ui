//! 工作台宿主角色装配；位置资格始终在原树，不保存key→区域旁表。
use super::super::*;
use super::view_regions::ViewRegion;
use crate::core::{DockContainerMetadata, DockEmptyBehavior};

pub(in crate::editor::workbench) fn metadata(region: ViewRegion) -> DockContainerMetadata {
    DockContainerMetadata {
        role: Some(region.role().into()),
        empty: if region == ViewRegion::Editor {
            DockEmptyBehavior::KeepVisible
        } else {
            DockEmptyBehavior::KeepHidden
        },
    }
}
pub(in crate::editor::workbench) fn edge_metadata(
    root: Option<&DockNode>,
    direction: crate::DockDirection,
) -> Option<crate::core::DockContainerIntent> {
    let container = metadata(match direction {
        crate::DockDirection::Left => ViewRegion::PrimarySidebar,
        crate::DockDirection::Right => ViewRegion::SecondarySidebar,
        crate::DockDirection::Top | crate::DockDirection::Bottom => ViewRegion::Panel,
        crate::DockDirection::Center => ViewRegion::Editor,
    });
    let existing = root.and_then(|root| {
        group_ids(root, container.role.as_deref().expect("宿主role"))
            .into_iter()
            .next()
    });
    Some(existing.map_or_else(
        || crate::core::DockContainerIntent::Create(container),
        crate::core::DockContainerIntent::Existing,
    ))
}
pub(in crate::editor::workbench) fn group_ids(root: &DockNode, role: &str) -> Vec<String> {
    fn collect(node: &DockNode, role: &str, out: &mut Vec<String>) {
        match node {
            DockNode::Panel { id, container, .. } if container.role.as_deref() == Some(role) => {
                out.push(id.clone())
            }
            DockNode::Panel { .. } => {}
            DockNode::Split { first, second, .. } => {
                collect(first, role, out);
                collect(second, role, out);
            }
        }
    }
    let mut ids = Vec::new();
    collect(root, role, &mut ids);
    ids
}
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn attach_in_region(
        &mut self,
        tab: DockPanelTab,
        region: ViewRegion,
    ) -> bool {
        self.attach_in_container(tab, metadata(region))
            .unwrap_or(false)
    }
    pub(in crate::editor::workbench) fn attach_in_container(
        &mut self,
        tab: DockPanelTab,
        container: DockContainerMetadata,
    ) -> Result<bool, String> {
        container.validate().map_err(str::to_owned)?;
        let role = container.role.as_deref().ok_or("工作台容器缺少明确role")?;
        if let Some(id) = self.dock_layout.panel_for_tab(&tab.key) {
            self.dock_layout.set_panel_visible(&id, true);
            self.dock_layout.activate_tab_by_key(&tab.key);
            return Ok(true);
        }
        let target = self
            .dock_layout
            .root
            .as_ref()
            .and_then(|root| group_ids(root, role).into_iter().next());
        if let Some(target) = target {
            let attached = self.dock_layout.attach_tab_to_panel(
                tab,
                &target,
                crate::DockDirection::Center,
                None,
            );
            if attached {
                self.dock_layout.set_panel_visible(&target, true);
            }
            return Ok(attached);
        }
        let direction = match ViewRegion::from_role(Some(role)) {
            ViewRegion::Editor => {
                if self.dock_layout.root.is_none() {
                    crate::DockDirection::Center
                } else {
                    crate::DockDirection::Right
                }
            }
            ViewRegion::PrimarySidebar => crate::DockDirection::Left,
            ViewRegion::SecondarySidebar => crate::DockDirection::Right,
            ViewRegion::Panel => crate::DockDirection::Bottom,
            ViewRegion::Unassigned => return Err(format!("缺少可归还的原容器：{role}")),
        };
        Ok(self
            .dock_layout
            .attach_tab_at_edge(tab, direction, container))
    }
    /// 新视图提供者默认目的；不能用它解释已存在/浮动Tab的当前位置。
    pub(in crate::editor::workbench) fn default_region_for_new_view(
        &self,
        key: &str,
    ) -> ViewRegion {
        match key {
            "hierarchy" | "explorer" | "source_control" => ViewRegion::PrimarySidebar,
            "tools" if self.profile.layout.sidebar_function_tabs => ViewRegion::PrimarySidebar,
            "tools" | "inspector" => ViewRegion::SecondarySidebar,
            "ai_assistant" if self.profile.compact_shell => ViewRegion::SecondarySidebar,
            "ai_assistant" | "console" | "terminal" | "output_log" => ViewRegion::Panel,
            "project" if self.profile.layout.sidebar_function_tabs => ViewRegion::PrimarySidebar,
            "project" => ViewRegion::Panel,
            _ => self.read_state(|state| {
                state
                    .registered_host_panels
                    .get(key)
                    .map_or(ViewRegion::Editor, |panel| {
                        if panel.descriptor.category == "diagnostics" {
                            ViewRegion::Panel
                        } else {
                            let target = self.view_region(&panel.target_panel_id);
                            if target != ViewRegion::Unassigned {
                                target
                            } else {
                                ViewRegion::Editor
                            }
                        }
                    })
            }),
        }
    }
}
