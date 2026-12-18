//! 仅初始化项目壳。停靠树恢复与文档切换都不重新布局，沿用同一个层级选择和历史。
use super::*;
use crate::core::SplitDirection;

impl EditorWorkbench {
    /// 文档切换只收起默认独立层级，不抢回用户隐藏、移动或合并的视图。
    pub(in crate::editor::workbench) fn contextual_hierarchy(&mut self, scene: bool) {
        let id = "project-object-tree";
        let held = self.read_state(|s| s.project_browser.hierarchy_parked);
        let exclusive = self
            .dock_layout
            .panel(id)
            .is_some_and(|p| p.tabs.len() == 1 && p.tabs[0].key == "hierarchy");
        let mut park = false;
        if exclusive && self.dock_layout.maximized_panel().is_none() {
            if scene && held {
                self.dock_layout.set_panel_visible(id, true);
            } else if !scene && (held || self.dock_layout.is_panel_visible(id)) {
                self.dock_layout.set_panel_visible(id, false);
                park = true;
            }
        }
        if held != park {
            self.with_state(|s| s.project_browser.hierarchy_parked = park);
        }
    }

    pub(super) fn arrange_project_sidebar(&mut self) {
        let Some(hierarchy) = self.dock_layout.take_tab_by_key("hierarchy") else {
            return;
        };
        if !self.profile.persistent_toolbar() || !self.profile.layout.sidebar_function_tabs {
            return;
        }
        // 文件和层级上下分栏。两个容器共享主侧栏角色，原侧栏隐藏命令可同时收起。
        fn split(node: &mut DockNode, tab: &DockPanelTab) -> bool {
            match node {
                DockNode::Split { first, second, .. } => split(first, tab) || split(second, tab),
                DockNode::Panel {
                    tabs, container, ..
                } if tabs.iter().any(|t| t.key == "explorer") => {
                    let tree = DockNode::Panel {
                        id: "project-object-tree".into(),
                        tabs: vec![tab.clone()],
                        active_tab: 0,
                        container: container.clone(),
                    };
                    *node = DockNode::new_split(
                        "project-sidebar".into(),
                        SplitDirection::Vertical,
                        0.48,
                        node.clone(),
                        tree,
                    );
                    true
                }
                _ => false,
            }
        }
        if let Some(root) = self.dock_layout.root.as_mut() {
            split(root, &hierarchy);
        }
    }
}
