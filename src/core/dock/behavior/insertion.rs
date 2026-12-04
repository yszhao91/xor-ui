//! 新容器身份和角色只由目的原容器/显式宿主意图决定。
use super::*;
impl DockLayout {
    pub(in super::super) fn wrap_root_with_tab_at_edge(
        root: Option<DockNode>,
        direction: DockDirection,
        tab: PanelTab,
        container: DockContainerMetadata,
    ) -> DockNode {
        let id = root
            .as_ref()
            .map(|root| Self::unique_panel_id(root, &tab.key))
            .unwrap_or_else(|| tab.key.clone());
        let panel = DockNode::Panel {
            id: id.clone(),
            tabs: vec![tab],
            active_tab: 0,
            container,
        };
        let Some(root) = root else {
            return panel;
        };
        let split_id = Self::unique_panel_id(
            &root,
            &format!("split_edge_{direction:?}_{id}").to_lowercase(),
        );
        match direction {
            DockDirection::Left => {
                DockNode::new_split(split_id, SplitDirection::Horizontal, 0.24, panel, root)
            }
            DockDirection::Right => {
                DockNode::new_split(split_id, SplitDirection::Horizontal, 0.76, root, panel)
            }
            DockDirection::Top => {
                DockNode::new_split(split_id, SplitDirection::Vertical, 0.28, panel, root)
            }
            DockDirection::Bottom => {
                DockNode::new_split(split_id, SplitDirection::Vertical, 0.72, root, panel)
            }
            DockDirection::Center => root,
        }
    }
    pub(super) fn unique_panel_id(root: &DockNode, preferred: &str) -> String {
        if root.find_node(preferred).is_none() {
            return preferred.to_string();
        }
        for index in 1.. {
            let candidate = format!("{preferred}_{index}");
            if root.find_node(&candidate).is_none() {
                return candidate;
            }
        }
        unreachable!("有限树总有未使用ID")
    }
    pub(in super::super) fn split_panel_with_tab(
        node: &mut DockNode,
        target: &str,
        direction: DockDirection,
        tab: PanelTab,
        container: Option<DockContainerMetadata>,
    ) -> bool {
        if direction == DockDirection::Center {
            return Self::add_tab_to_panel(node, target, tab);
        }
        let Some(original) = node.find_node(target).and_then(DockNode::panel_ref) else {
            return false;
        };
        let metadata = container.unwrap_or_else(|| original.container.for_split());
        let id = Self::unique_panel_id(node, &tab.key);
        let split_id = Self::unique_panel_id(node, &format!("split_{target}_{id}"));
        let panel = DockNode::Panel {
            id,
            tabs: vec![tab],
            active_tab: 0,
            container: metadata,
        };
        fn insert(
            node: &mut DockNode,
            target: &str,
            direction: DockDirection,
            panel: DockNode,
            split_id: &str,
        ) -> bool {
            match node {
                DockNode::Panel { id, .. } if id == target => {
                    let old = node.clone();
                    let (axis, ratio, first, second) = match direction {
                        DockDirection::Left => (SplitDirection::Horizontal, 0.32, panel, old),
                        DockDirection::Right => (SplitDirection::Horizontal, 0.68, old, panel),
                        DockDirection::Top => (SplitDirection::Vertical, 0.32, panel, old),
                        DockDirection::Bottom => (SplitDirection::Vertical, 0.68, old, panel),
                        DockDirection::Center => unreachable!("Center已走原合并"),
                    };
                    *node = DockNode::new_split(split_id.into(), axis, ratio, first, second);
                    true
                }
                DockNode::Panel { .. } => false,
                DockNode::Split { first, second, .. } => {
                    insert(first, target, direction, panel.clone(), split_id)
                        || insert(second, target, direction, panel, split_id)
                }
            }
        }
        insert(node, target, direction, panel, &split_id)
    }
}
