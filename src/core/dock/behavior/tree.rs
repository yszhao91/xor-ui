//! tree：复用原类型和状态，保留原执行顺序。
use super::*;

impl DockLayout {
    /// 从原树移除指定标签，按原容器的空组规则保留或收拢节点。
    pub(in crate::core::dock) fn remove_tab_from_tree(
        node: DockNode,
        source_node_id: &str,
        tab_index: usize,
    ) -> (Option<DockNode>, Option<PanelTab>) {
        match node {
            DockNode::Panel {
                id,
                mut tabs,
                mut active_tab,
                container,
            } => {
                if id != source_node_id || tab_index >= tabs.len() {
                    return (
                        Some(DockNode::Panel {
                            id,
                            tabs,
                            active_tab,
                            container,
                        }),
                        None,
                    );
                }

                let removed = tabs.remove(tab_index);
                if tabs.is_empty() {
                    let retained =
                        (container.empty != DockEmptyBehavior::Remove).then_some(DockNode::Panel {
                            id,
                            tabs,
                            active_tab: 0,
                            container,
                        });
                    (retained, Some(removed))
                } else {
                    active_tab = if tab_index < active_tab {
                        active_tab - 1
                    } else {
                        active_tab.min(tabs.len() - 1)
                    };
                    (
                        Some(DockNode::Panel {
                            id,
                            tabs,
                            active_tab,
                            container,
                        }),
                        Some(removed),
                    )
                }
            }
            DockNode::Split {
                id,
                direction,
                ratio,
                first,
                second,
            } => {
                let (first, removed) =
                    Self::remove_tab_from_tree(*first, source_node_id, tab_index);
                if removed.is_some() {
                    return (
                        Self::join_split_children(id, direction, ratio, first, Some(*second)),
                        removed,
                    );
                }

                let (second, removed) =
                    Self::remove_tab_from_tree(*second, source_node_id, tab_index);
                (
                    Self::join_split_children(id, direction, ratio, first, second),
                    removed,
                )
            }
        }
    }

    pub(super) fn join_split_children(
        id: String,
        direction: SplitDirection,
        ratio: f32,
        first: Option<DockNode>,
        second: Option<DockNode>,
    ) -> Option<DockNode> {
        match (first, second) {
            (Some(first), Some(second)) => Some(DockNode::Split {
                id,
                direction,
                ratio,
                first: Box::new(first),
                second: Box::new(second),
            }),
            (Some(only), None) | (None, Some(only)) => Some(only),
            (None, None) => None,
        }
    }

    pub(in super::super) fn add_tab_to_panel(
        node: &mut DockNode,
        target_node_id: &str,
        tab: PanelTab,
    ) -> bool {
        match node {
            DockNode::Panel {
                id,
                tabs,
                active_tab,
                ..
            } => {
                if id != target_node_id {
                    return false;
                }

                if let Some(index) = tabs.iter().position(|existing| existing.key == tab.key) {
                    *active_tab = index;
                } else {
                    tabs.push(tab);
                    *active_tab = tabs.len().saturating_sub(1);
                }
                true
            }
            DockNode::Split { first, second, .. } => {
                Self::add_tab_to_panel(first, target_node_id, tab.clone())
                    || Self::add_tab_to_panel(second, target_node_id, tab)
            }
        }
    }

    pub(in super::super) fn close_tab(&mut self, panel_id: &str, tab_index: usize) -> bool {
        let Some(root) = self.root.as_mut() else {
            return false;
        };
        let Some(DockNode::Panel {
            tabs,
            active_tab,
            container,
            ..
        }) = root.find_node_mut(panel_id)
        else {
            return false;
        };

        if (tabs.len() <= 1 && container.empty == DockEmptyBehavior::Remove)
            || tab_index >= tabs.len()
            || !tabs[tab_index].closable
        {
            return false;
        }

        tabs.remove(tab_index);
        if *active_tab >= tabs.len() {
            *active_tab = tabs.len().saturating_sub(1);
        } else if tab_index < *active_tab {
            *active_tab -= 1;
        }
        true
    }
}

#[test]
fn removing_a_background_tab_keeps_the_same_active_file_identity() {
    let node = DockNode::Panel {
        id: "files".into(),
        container: DockContainerMetadata::default(),
        active_tab: 1,
        tabs: vec![
            PanelTab::new("a", "a"),
            PanelTab::new("b", "b"),
            PanelTab::new("c", "c"),
        ],
    };
    let (node, removed) = DockLayout::remove_tab_from_tree(node, "files", 0);
    assert_eq!(removed.unwrap().key, "a");
    let Some(DockNode::Panel {
        tabs, active_tab, ..
    }) = node
    else {
        panic!("文件组应保持")
    };
    assert_eq!(tabs[active_tab].key, "b");
}
